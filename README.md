<div align="center">
  <img src="docs/assets/logo.svg" width="96" alt="QLRust logo">
  <h1>QLRust</h1>
  <p><strong>按一下空格，即刻预览。</strong><br>
  Windows 上原生、轻量的 QuickLook 替代品 —— 图片 / PDF / Office / 音视频 / 压缩包，全部内置渲染。</p>

  [![Version](https://img.shields.io/badge/version-1.15.18-2563eb?style=flat-square)](https://github.com/Jensen-Yao/QuickLook-R/releases)
  [![License](https://img.shields.io/badge/license-GPL--3.0--or--later-111827?style=flat-square)](LICENSE)
  [![Platform](https://img.shields.io/badge/platform-Windows%2010%2F11%20x64-0ea5e9?style=flat-square)](#安装)
  [![Rust](https://img.shields.io/badge/Rust-1.85%2B-orange?style=flat-square&logo=rust&logoColor=white)](Cargo.toml)
  [![Tests](https://img.shields.io/badge/tests-558%20passed-16a34a?style=flat-square)](scripts/verify-layers.ps1)

  <p>
    <a href="https://github.com/Jensen-Yao/QuickLook-R/releases/download/v1.15.18/qlrust-1.15.18-win64.zip"><strong>⬇ 下载 1.15.18 绿色版</strong></a>
    &nbsp;·&nbsp; <a href="https://jensen-yao.github.io/QuickLook-R/">在线主页</a>
    &nbsp;·&nbsp; <a href="CHANGELOG.md">更新日志</a>
    &nbsp;·&nbsp; <a href="docs/TROUBLESHOOTING.md">故障排查</a>
  </p>
</div>

![QLRust 概览](docs/assets/og-image.png)

**QLRust** 使用 Rust 从零重写：在资源管理器里选中任意文件，按 **空格** 立刻弹出原生预览，再按一次或按 `Esc` 收起。单进程 Win32 原生窗口，主程序约 **4.4 MB**，随包提供 PDFium 与 libmpv，**不需要安装 Office、.NET 或 VC 运行时**。当前版本 **1.15.18**。

> 本仓库是 QuickLook-R 的公开发行仓库；上游项目见 [Lovepeace-art/QuickLook-R](https://github.com/Lovepeace-art/QuickLook-R)。问题反馈与下载请以本仓库为准。

## ✨ 为什么选 QLRust

- **秒开**：冷启动到画面就绪约 0.1–0.25 秒，图片 / PDF / 文本 / 表格切换几乎无感。
- **真正内置渲染**：docx / pptx / xlsx / xls / PDF / PSD / EPUB / SVG / HTML 全部原生解析与排版，不依赖 Office 或浏览器内核。
- **极轻量**：单 exe 4.4 MB，空闲常驻约 10.6 MB，内存占用远低于 Electron / WPF 方案。
- **视频有声音**：内嵌 libmpv（GPU 解码 + 自带音频输出），音画同步，支持进度条与滚轮缩放。
- **多窗口对照**：点顶栏「锁」把当前预览钉住并另开一窗继续跟随选中，可同时比较多个文件。
- **插件化**：进程内 C ABI 插件——字体（ttf/otf/ttc/otc）、现代图片（HEIC/AVIF/RAW）、tar、字幕/邮件/快捷方式、旧 Office 系统保真等。
- **本地优先**：预览渲染完全在本机完成，不会上传文件；只有自动更新会访问网络且强制 HTTPS + SHA-256 校验。
- **免费开源**：GPL-3.0-or-later，源码、构建脚本与 558 项单元测试全部公开。

## 🖼️ 预览效果

<table>
  <tr>
    <td width="50%"><img src="docs/screenshots/preview-image.png" alt="图片预览"></td>
    <td width="50%"><img src="docs/screenshots/preview-pdf.png" alt="PDF 预览"></td>
  </tr>
  <tr>
    <td width="50%"><img src="docs/screenshots/preview-sheet.png" alt="xlsx 表格预览"></td>
    <td width="50%"><img src="docs/screenshots/preview-office-pptx.png" alt="pptx 演示文稿预览"></td>
  </tr>
  <tr>
    <td width="50%"><img src="docs/screenshots/preview-video.png" alt="视频预览"></td>
    <td width="50%"><img src="docs/screenshots/preview-office.png" alt="docx 文档预览"></td>
  </tr>
  <tr>
    <td width="50%"><img src="docs/screenshots/preview-archive.png" alt="压缩包预览"></td>
    <td width="50%"><img src="docs/screenshots/preview-markdown.png" alt="Markdown 预览"></td>
  </tr>
</table>

更多截图（文本 / 代码 / 音频 / HTML / SVG / 设置界面）在 [docs/screenshots](docs/screenshots/)。

## 🚀 快速开始

### 绿色版（推荐）

1. 下载 [qlrust-1.15.18-win64.zip](https://github.com/Jensen-Yao/QuickLook-R/releases/download/v1.15.18/qlrust-1.15.18-win64.zip)（约 20.5 MB，含 exe、6 个 DLL 插件、`pdfium.dll`、`libmpv-2.dll` 与 `SHA256SUMS.txt`）。
2. 解压到任意目录，双击 `qlrust.exe`。
3. 在资源管理器选中文件，按 **空格** 预览；`Esc` 收起。

目录里存在 `portable.lock` 时是**便携模式**：配置与日志写在同目录 `UserData\`，不写注册表。首次运行若出现 SmartScreen 提示（未做代码签名），选「更多信息 → 仍要运行」即可。

### 安装版（免管理员）

装到 `%LOCALAPPDATA%\Programs\QLRust`，可选开机自启（登录后静默进托盘）：

```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File scripts\install.ps1 -Autostart
# 卸载：
powershell -NoProfile -ExecutionPolicy Bypass -File "%LOCALAPPDATA%\Programs\QLRust\uninstall.ps1"
```

安装器默认**不抢占任何文件关联**（双击仍用原来的程序）；如想出现在「打开方式」候选列表，追加 `-Associate`。

### 操作键位

| 按键 | 作用 |
| --- | --- |
| `Space` | 打开 / 收起当前选中文件的预览 |
| `Esc` | 关闭光标所在的预览窗 |
| `PageDown` / `PageUp` | PDF / docx / pptx 翻页 |
| 滚轮 | 滚动；图片为缩放（`Ctrl+滚轮` 文本类字号缩放） |
| `+` / `-` / `=` | 放大 / 缩小 / 恢复 |
| `↓` / `↑` | 滚动一行 |
| `Ctrl+C` | 复制表格选中单元格 |
| 顶栏「锁」 | 锁定当前窗口，另开一窗继续对照 |

## 📦 支持的格式

| 类别 | 常见扩展名 | 渲染方式 |
| --- | --- | --- |
| 图片 | png / jpg / jpeg / gif / bmp / webp / tiff / ico / **psd / psb** | 内置（WIC / 纯 Rust），含 EXIF 方向 |
| PDF | pdf | 内置，PDFium 动态加载 |
| 矢量 / 网页 | svg / html / htm | 内置（D2D SVG / 自写 HTML 解析） |
| 文本 / 代码 | txt / log / ini / csv / tsv / 源码… | 内置，语法着色、自动换行、字号缩放 |
| Markdown | md / markdown | 内置轻量排版 |
| 电子书 | epub | 内置按 spine 逐章排版 |
| 表格 | xlsx / xlsm / xltx / xltm / **xls** | 内置原生网格，冻结窗格、公式缓存值、行列点选 |
| 文档 | docx / docm / dotx / dotm | 内置原生分页 + 连续纵向滚动 |
| 演示文稿 | pptx / pptm / potx / potm / ppsx / ppsm | 内置原生按页渲染 |
| 压缩包 | zip / cbz / jar / war / tar（插件） | 目录树 + 滚动 |
| 文件夹 | 任意目录 | 目录树 + 系统图标 + 计数 / 总大小 |
| 音频 | wav / mp3 / m4a / flac…（MCI / 系统解码） | 播放条 + 定位 |
| 视频 | mp4 / mkv / webm… | libmpv 内嵌 GPU 解码 + 音频 |
| 字体（插件） | ttf / otf / ttc / otc | 字体样本页 |
| 现代图片（插件） | heic / heif / avif / RAW | WIC 扩展解码 |
| 字幕 / 邮件 / 快捷方式（插件） | srt / vtt / ass / eml / torrent / lnk | 文本 / 结构化预览 |
| 系统保真（插件） | odt / ods / odp / doc / ppt / rtf / xps | 交给系统 `IPreviewHandler`（需本机有对应软件） |

共 **168 个内置扩展名**、**11 类格式后端**，插件再扩展 66 项；设置里可逐类切换「内置 / 保真（系统处理器）」。

## 🧩 功能特性

- **跟随资源管理器**：多标签、桌面选中项均可跟随；单实例转发，新文件复用同一窗口。
- **对比模式（多窗口 / 锁）**：可叠多个锁定窗，各自独立缩放、翻页、拖边与表格点选，互不影响。
- **交互细节**：文本可鼠标选中复制；PDF 带书签目录；图片滚轮缩放支持 480 ms 补间动画（设置可关）；窗口按素材比例锁定，横图 / 横版 PDF 不再开成竖窗。
- **设置中心**：快捷键、图片缩放动画、格式后端、插件开关、更新与启动（置顶 / 热键 / 开机自启 / 内容缩放 / 自动重载 / 隐藏托盘）。
- **自动更新**：后台静默检查只弹托盘气泡；下载后校验 SHA-256 并覆盖安装、保留 `UserData`；不可写目录回退为手动解压。
- **插件系统**：进程内 C ABI（`ABI_VERSION = 1`），扫描 `plugins\*.dll`；官方包内置 6 个正式插件，示例插件不随包。
- **可靠退出 / 异常恢复**：单实例互斥、崩溃日志、异常路径明确提示（缺 DLL 时不会静默失败）。

## ⚡ 性能实测

同机对比（2026-12-20，Windows 10 22H2 / i5-12400F / 16 GB，同一批 18 个夹具，QLRust 1.15.16 vs [QuickLook](https://github.com/QL-Win/QuickLook) 4.6.0）：

| 指标 | QLRust | QuickLook 4.6.0 |
| --- | ---: | ---: |
| 冷启动 · 进程 → 窗口出现 | **66–112 ms** | 1309–1365 ms |
| 冷启动 · 进程 → 画面就绪 | **126–249 ms** | 1373–1397 ms |
| 预览窗口出现（均值） | **53 ms** | 137 ms |
| 首帧稳定（中位） | **195 ms** | 620 ms |
| 空闲内存 / 句柄 / 线程 | **10.6 MB / 198 / 7** | 175.8 MB / 1705 / 21 |
| 分发包 / 主程序 | **21.1 MB / 4.3 MB** | 297.5 MB / 1670 个文件 |
| 能出窗的夹具 | **18 / 18** | 14 / 18 |

> 1.15.18 本机实测：图片预览首帧 9 ms、PDF 4 ms、视频（libmpv）3 秒片源正常起播并播完。
> 完整逐夹具数据与测量口径：[COMPARE-live-1.15.16-quicklook-4.6.0.md](docs/dev/COMPARE-live-1.15.16-quicklook-4.6.0.md)。

## 🛠️ 从源码构建

要求：Windows 10/11 x64、Rust **1.85+**（edition 2024）。本机缺少 Windows SDK `rc.exe` 时，构建会跳过图标/版本资源嵌入（不影响功能）。

```powershell
# 若 cargo 不在 PATH，先把 <Rust 安装目录>\bin 加入 PATH
$env:TEMP = $env:TMP = "$PWD\target\test-temp"
cargo build --release            # 产物：target\release\qlrust.exe + qlr_plugin_*.dll
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo test --workspace
```

打包（需要 `pdfium.dll` 与 `libmpv-2.dll`，可从 Releases 的完整包中取）：

```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File scripts\pack.ps1 -Version 1.15.18 `
  -Pdfium <pdfium.dll路径> -MpvDll <libmpv-2.dll路径>
```

## 🧪 验证

当前基线（1.15.18，本机）：

- `cargo test --workspace --no-fail-fast` → **558 passed / 0 failed / 18 ignored**
- `cargo fmt --all -- --check`、`cargo clippy --all-targets -- -D warnings` → 0 警告
- `scripts/verify-layers.ps1`（分层守卫）→ **19 PASS**
- `scripts/verify-docsync.ps1`（README 与源码版本/扩展名/格式类数对账）→ **8 PASS**
- `scripts/verify-prod-panics.ps1` → **3 PASS**（生产 unwrap=17 ≤ 基线 18）
- `scripts/verify-unsafe-safety.ps1` → **2 PASS**（unsafe 均有 SAFETY 注释）

端到端脚本（需真实桌面；缺夹具时相关检查自动 SKIP）：
`smoke.ps1`、`verify-media.ps1`、`verify-docx.ps1`、`verify-pptx.ps1`、`verify-sheet.ps1`、`verify-pdf.ps1`、`verify-archive.ps1`、`verify-mediashape.ps1`、`verify-multiwin.ps1`、`verify-newfmt.ps1`、`verify-folder.ps1`、`verify-residency.ps1`、`bench.ps1`、`stress.ps1`。夹具用 `scripts\make-fixtures.ps1` 生成。

开发文档：[ARCH.md](docs/dev/ARCH.md)（进程/线程/窗口/渲染模型）、[CONVENTIONS.md](docs/dev/CONVENTIONS.md)（320+ 条踩坑记录）、[LOG.md](docs/dev/LOG.md)（版本变更与实测数字）、[HANDOFF.md](docs/dev/HANDOFF.md)（接力状态）、[AGENTS.md](AGENTS.md)（协作约定）。

## ❓ 常见问题

<details>
<summary><strong>SmartScreen 提示「Windows 已保护你的电脑」？</strong></summary>

未购买代码签名证书所致。点「更多信息 → 仍要运行」即可；也可以从源码自行构建。
</details>

<details>
<summary><strong>视频没有画面 / 没有声音？</strong></summary>

确认 `libmpv-2.dll`、`libgcc_s_seh-1.dll`、`libwinpthread-1.dll` 与 `qlrust.exe` 同目录。1.15.10 起已移除 Media Foundation 回退，缺失时日志会明确报错，请使用完整发布包。
</details>

<details>
<summary><strong>PDF 不显示？</strong></summary>

确认同目录存在 `pdfium.dll`（随发布包提供）。
</details>

<details>
<summary><strong>按空格没反应？</strong></summary>

1) 确认 `qlrust.exe` 正在运行（托盘有图标）；2) 预览目标窗口不能是提权窗口（Windows UIPI 限制，管理员窗口里按空格普通进程收不到）；3) 检查快捷键是否被其它程序占用（设置 → 快捷键）。
</details>

<details>
<summary><strong>配置与日志在哪里？</strong></summary>

便携版：`<exe 目录>\UserData\`（`config.json`、`logs\app.log`）；安装版：`%LOCALAPPDATA%\QLrust\`。
</details>

<details>
<summary><strong>怎么卸载？</strong></summary>

安装版可用「设置 → 应用 → QLRust」或运行 `%LOCALAPPDATA%\Programs\QLRust\uninstall.ps1`；绿色版直接删除目录即可。
</details>

## 🤝 贡献与反馈

- Bug 与建议请提 [Issue](https://github.com/Jensen-Yao/QuickLook-R/issues)。
- 提交代码前请先读 [AGENTS.md](AGENTS.md) 与 [docs/dev/CONVENTIONS.md](docs/dev/CONVENTIONS.md)，并确保 `cargo test` 与静态守卫脚本全绿。
- 这是一个纯 Win32 / Rust 项目：FFI 只允许落在 `qlr-platform`，渲染与排版在 `qlr-render`，`qlr-core` 零 `windows` 依赖。

## 🙏 致谢

- **[QuickLook](https://github.com/QL-Win/QuickLook)**（Paddy Xu）：交互范式（空格预览、跟随资源管理器、插件化）与大量行为契约的来源；本项目为**独立重写**，代码不拷贝。
- **[PDFium](https://pdfium.googlesource.com/pdfium/)**（BSD-3-Clause）：PDF 光栅化，运行时动态加载，随发布包提供。
- **[windows-rs](https://github.com/microsoft/windows-rs)**（MIT OR Apache-2.0）：Win32 / COM / Direct2D 绑定。
- **[libmpv](https://github.com/mpv-player/mpv)**：视频解码 / 渲染 / 音频输出（随包提供精简自编译版）。
- 以及所有在 GDI / Direct2D / `IPreviewHandler` 上踩过坑并留下记录的开发者。

## 📄 许可

**GPL-3.0-or-later**。全文见 [LICENSE](LICENSE)，来源与第三方组件说明见 [NOTICE.md](NOTICE.md)。

与上游 QuickLook 同许可：本项目为独立重写（代码不从上游拷贝），但行为契约大量参考上游，按衍生作品对待。

---

<div align="center">
  <sub>Made with Rust · 按一下空格，即刻预览。</sub>
</div>
