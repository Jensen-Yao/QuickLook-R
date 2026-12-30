//! QLRust 格式扩展插件：**tar 归档目录列表**（纯文本，零外部依赖）。
//!
//! 只处理未压缩的 `.tar`（ustar / GNU / PAX）。不处理 `.tgz/.tar.gz`（需要 gzip 解压，
//! 与本插件的零依赖约定冲突，后续单独评估）。
//! 走 `qlr_plugin_text` 文本通道；位图 `qlr_plugin_render` 恒失败。

use std::io::Read;
use std::path::Path;

use qlr_plugin_api::{
    ABI_VERSION, QlrImage, QlrPluginFreeFn, QlrPluginInfo, QlrPluginInfoFn, QlrPluginRenderFn,
    QlrPluginTextFn, QlrPluginTextFreeFn, RENDER_FAILED, RENDER_OK,
};

const NAME: &[u8] = "格式扩展：tar 归档目录".as_bytes();
const EXTS: &[u8] = b"tar";

const MAX_ENTRIES: usize = 2000;
const MAX_LONGNAME: u64 = 64 * 1024;

#[unsafe(no_mangle)]
pub extern "C" fn qlr_plugin_info() -> QlrPluginInfo {
    QlrPluginInfo {
        abi_version: ABI_VERSION,
        name: NAME.as_ptr(),
        name_len: NAME.len() as u32,
        extensions: EXTS.as_ptr(),
        extensions_len: EXTS.len() as u32,
    }
}

/// # Safety
///
/// `path` 指向 `path_len` 字节的有效 UTF-8 路径；`out_ptr`/`out_len` 可写。
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qlr_plugin_text(
    path: *const u8,
    path_len: usize,
    out_ptr: *mut *mut u8,
    out_len: *mut usize,
) -> i32 {
    if out_ptr.is_null() || out_len.is_null() || path.is_null() || path_len == 0 {
        return RENDER_FAILED;
    }
    let bytes = unsafe { std::slice::from_raw_parts(path, path_len) };
    let Ok(text) = std::str::from_utf8(bytes) else {
        return RENDER_FAILED;
    };
    let Some(lines) = tar_outline(Path::new(text)) else {
        return RENDER_FAILED;
    };
    let boxed = lines.join("\r\n").into_bytes().into_boxed_slice();
    let len = boxed.len();
    let raw = Box::into_raw(boxed) as *mut u8;
    unsafe {
        *out_ptr = raw;
        *out_len = len;
    }
    RENDER_OK
}

/// # Safety
///
/// `ptr` 必须来自 [`qlr_plugin_text`]，`len` 为其长度；只能释放一次。
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qlr_plugin_text_free(ptr: *mut u8, len: usize) {
    if ptr.is_null() || len == 0 {
        return;
    }
    unsafe {
        drop(Box::from_raw(core::ptr::slice_from_raw_parts_mut(ptr, len)));
    }
}

/// # Safety
///
/// 本插件只走文本通道，恒失败。
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qlr_plugin_render(
    _path: *const u8,
    _path_len: usize,
    _max_width: u32,
    _max_height: u32,
    _out: *mut QlrImage,
) -> i32 {
    RENDER_FAILED
}

/// # Safety
///
/// 位图路径不会填 `image`，忽略。
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qlr_plugin_free(_image: *mut QlrImage) {}

const _: QlrPluginInfoFn = qlr_plugin_info;
const _: QlrPluginRenderFn = qlr_plugin_render;
const _: QlrPluginFreeFn = qlr_plugin_free;
const _: QlrPluginTextFn = qlr_plugin_text;
const _: QlrPluginTextFreeFn = qlr_plugin_text_free;

// ---------------------------------------------------------------- 解析

pub fn tar_outline(path: &Path) -> Option<Vec<String>> {
    let file = std::fs::File::open(path).ok()?;
    Some(tar_outline_from_reader(std::io::BufReader::new(file)))
}

/// 从任意 `Read` 解析 tar 目录；坏数据尽量列出已读到的条目。
pub fn tar_outline_from_reader<R: Read>(mut r: R) -> Vec<String> {
    let mut entries: Vec<String> = Vec::new();
    let mut total: u64 = 0;
    let mut long_name: Option<String> = None;
    let mut pax_path: Option<String> = None;
    let mut hdr = [0u8; 512];
    const MAX_HEADERS: usize = 20_000;
    let mut headers_seen = 0usize;

    loop {
        if entries.len() >= MAX_ENTRIES || headers_seen >= MAX_HEADERS {
            entries.push(format!("… 超过 {MAX_ENTRIES} 项，其余省略"));
            break;
        }
        headers_seen += 1;
        if r.read_exact(&mut hdr).is_err() {
            break;
        }
        if hdr.iter().all(|&b| b == 0) {
            break; // 结束块
        }
        let Some(size) = parse_size(&hdr[124..136]) else {
            break;
        };
        if size > (1u64 << 40) {
            break; // 明显畸形
        }
        let typeflag = hdr[156];
        let raw_name = parse_str(&hdr[0..100]);
        let prefix = parse_str(&hdr[345..500]);

        // 长名字（GNU 'L'）与 PAX（'x' / 'g'）单独读数据块，但也计入总头数防无限循环。
        if typeflag == b'L' {
            long_name = read_data_bytes(&mut r, size).map(|b| {
                let end = b.iter().position(|&x| x == 0).unwrap_or(b.len());
                String::from_utf8_lossy(&b[..end]).into_owned()
            });
            continue;
        }
        if typeflag == b'x' || typeflag == b'g' {
            if let Some(data) = read_data_bytes(&mut r, size)
                && typeflag == b'x'
                && let Some(p) = pax_extract(&data, b"path")
            {
                pax_path = Some(p);
            }
            continue;
        }

        let full = if !prefix.is_empty() {
            format!("{prefix}/{raw_name}")
        } else {
            raw_name
        };
        let gn = long_name.take();
        let px = pax_path.take();
        let full = gn.or(px).unwrap_or(full);

        match typeflag {
            b'5' => entries.push(format!("d  {}/", full.trim_end_matches('/'))),
            b'2' => entries.push(format!("l  {full}")),
            _ => {
                entries.push(format!("f  {full}  ({})", human_size(size)));
                total += size;
            }
        }
        skip_data(&mut r, size);
    }

    let mut out = vec!["── tar 归档 ──".to_string()];
    let files = entries.iter().filter(|l| l.starts_with('f')).count();
    let dirs = entries.iter().filter(|l| l.starts_with('d')).count();
    out.push(format!(
        "条目: {}（文件 {files} / 目录 {dirs}）",
        entries.len()
    ));
    out.push(format!("文件总大小: {}", human_size(total)));
    out.push(String::new());
    out.extend(entries);
    out
}

/// 读 `size` 字节原始数据，然后跳过对齐填充（不做 lossy UTF-8 替换，避免破坏 PAX 字节长度）。
fn read_data_bytes<R: Read>(r: &mut R, size: u64) -> Option<Vec<u8>> {
    if size > MAX_LONGNAME {
        skip_data(r, size);
        return None;
    }
    let mut buf = vec![0u8; size as usize];
    if r.read_exact(&mut buf).is_err() {
        return None;
    }
    skip_padding(r, size);
    Some(buf)
}

fn skip_data<R: Read>(r: &mut R, size: u64) {
    let mut left = size;
    let mut buf = [0u8; 8192];
    while left > 0 {
        let take = left.min(buf.len() as u64) as usize;
        if r.read_exact(&mut buf[..take]).is_err() {
            return;
        }
        left -= take as u64;
    }
    skip_padding(r, size);
}

fn skip_padding<R: Read>(r: &mut R, size: u64) {
    let pad = ((512 - (size % 512)) % 512) as usize;
    if pad > 0 {
        let mut buf = [0u8; 512];
        let _ = r.read_exact(&mut buf[..pad]);
    }
}

/// tar 头里的八进制数字字段，可能被空格 / NUL 包围；GNU 大文件用 base-256（最高位置 1）。
fn parse_size(field: &[u8]) -> Option<u64> {
    if field.first().is_some_and(|b| b & 0x80 != 0) {
        // 拒绝负数（次高位为 1）或超出 u64 范围的 base-256 值。
        if field[0] & 0x40 != 0 {
            return None;
        }
        let mut value: u64 = 0;
        for (i, &b) in field.iter().enumerate() {
            let b = if i == 0 { b & 0x7f } else { b };
            value = value.checked_shl(8)?.checked_add(u64::from(b))?;
        }
        return Some(value);
    }
    let text = field
        .iter()
        .copied()
        .skip_while(|&b| b == b' ' || b == 0)
        .take_while(|&b| b != 0 && b != b' ')
        .collect::<Vec<u8>>();
    if text.is_empty() {
        return Some(0);
    }
    u64::from_str_radix(&String::from_utf8_lossy(&text), 8).ok()
}

fn parse_str(field: &[u8]) -> String {
    let end = field.iter().position(|&b| b == 0).unwrap_or(field.len());
    String::from_utf8_lossy(&field[..end]).into_owned()
}

/// 从 PAX 扩展头原始字节里取某个记录（`<len> <key>=<value>\n`），绝不按 UTF-8 偏移切片。
fn pax_extract(data: &[u8], key: &[u8]) -> Option<String> {
    let mut rest = data;
    while !rest.is_empty() {
        let space = rest.iter().position(|&b| b == b' ')?;
        let len: usize = std::str::from_utf8(&rest[..space]).ok()?.parse().ok()?;
        let val_start = space.checked_add(1)?;
        if len < val_start || len > rest.len() {
            return None;
        }
        let record = &rest[val_start..len];
        if record.len() > key.len() && &record[..key.len()] == key && record[key.len()] == b'=' {
            let mut value = &record[key.len() + 1..];
            while let Some(stripped) = value.strip_suffix(b"\n") {
                value = stripped;
            }
            return Some(String::from_utf8_lossy(value).into_owned());
        }
        rest = &rest[len..];
    }
    None
}

fn human_size(bytes: u64) -> String {
    const UNITS: [&str; 5] = ["B", "KB", "MB", "GB", "TB"];
    let mut value = bytes as f64;
    let mut unit = 0;
    while value >= 1024.0 && unit < UNITS.len() - 1 {
        value /= 1024.0;
        unit += 1;
    }
    if unit == 0 {
        format!("{bytes} B")
    } else {
        format!("{value:.1} {}", UNITS[unit])
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    /// 造一个 512 字节 tar 头（不做真实校验和——解析器不校验）。
    fn header(name: &str, size: u64, typeflag: u8) -> [u8; 512] {
        let mut h = [0u8; 512];
        let nb = name.as_bytes();
        h[..nb.len().min(100)].copy_from_slice(&nb[..nb.len().min(100)]);
        let size_oct = format!("{:011o}", size);
        h[124..124 + size_oct.len().min(11)]
            .copy_from_slice(&size_oct.as_bytes()[..size_oct.len().min(11)]);
        h[156] = typeflag;
        h[257..263].copy_from_slice(b"ustar\0");
        h[263..265].copy_from_slice(b"00");
        h
    }

    fn build_tar() -> Vec<u8> {
        let mut out = Vec::new();
        let data = b"hello tar";
        out.extend_from_slice(&header("dir/", 0, b'5'));
        out.extend_from_slice(&header("dir/a.txt", data.len() as u64, b'0'));
        out.extend_from_slice(data);
        out.extend_from_slice(&vec![0u8; 512 - data.len()]);
        out.extend_from_slice(&[0u8; 1024]); // 结束
        out
    }

    #[test]
    fn parses_directories_and_files() {
        let out = tar_outline_from_reader(Cursor::new(build_tar()));
        assert!(out.iter().any(|l| l == "d  dir/"), "{out:?}");
        assert!(out.iter().any(|l| l.contains("dir/a.txt")), "{out:?}");
        assert!(out.iter().any(|l| l.contains("文件总大小")), "{out:?}");
    }

    #[test]
    fn empty_input_yields_empty_listing() {
        let out = tar_outline_from_reader(Cursor::new(Vec::<u8>::new()));
        assert!(out.iter().any(|l| l.contains("tar 归档")));
        assert!(out.iter().any(|l| l.contains("条目: 0")));
    }

    #[test]
    fn info_reports_tar_extension() {
        let info = qlr_plugin_info();
        assert_eq!(info.abi_version, ABI_VERSION);
        let exts = unsafe {
            core::str::from_utf8(core::slice::from_raw_parts(
                info.extensions,
                info.extensions_len as usize,
            ))
        }
        .unwrap();
        assert!(qlr_plugin_api::parse_extensions(exts).contains(&"tar".to_string()));
    }

    #[test]
    fn render_is_always_failed() {
        let mut image = QlrImage::empty();
        assert_eq!(
            unsafe { qlr_plugin_render(b"a.tar".as_ptr(), 5, 100, 100, &mut image) },
            RENDER_FAILED
        );
    }
}
