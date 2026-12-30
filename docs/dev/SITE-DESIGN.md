# 站点设计契约（docs/index.html）

> 2026-12-30 按 UIZZE `ui-design`（new-work / craft）工作流改造。改动页面前先读这份契约，保持同一套视觉语言。

## 目的与受众

- **目的**：让 Windows 用户/开发者在 10 秒内理解 QLRust 是什么，并完成下载（绿色版 / 安装版）或去 GitHub 看源码。
- **受众**：熟悉 QuickLook 的 Windows 用户、开发者；中文为主。
- **主操作**：下载 `qlrust-1.15.18-win64.zip`；次操作：查看 GitHub / 预览截图。

## 方向：纸面工具目录（Editorial Utility Ledger）

参考（UIZZE 本地参考库，仅取结构经验、不抄品牌）：

- **Normal Tools**（https://uizze.com/apps/1f8c13f2-7ef2-42e8-97af-aee67bf3d0b1）：米白纸面、衬线大标题、等宽小标签、目录式索引 + 彩色分类头 + 发丝分隔线 → 采用纸面/墨色/钴蓝配色与账本式排版。
- **Retool**（https://uizze.com/apps/de5bd1e4-ba3b-4330-a967-00e667a68a21）：一个超大主标题 + 单一主导入框 → 采用“一屏一个主张、一个主 CTA”，不堆多张卡片。
- **ToDesktop**（https://uizze.com/apps/2933719a-bfcf-45ac-9e79-42fea8466b95）：产品承诺 + 双 CTA + 证据列 → 采用主/次按钮层级与底部数值证明。

刻意避免（UIZZE craft 的 habitual design）：渐变标题、玻璃拟态、图标+标题+描述的三列卡片网格、随意圆角胶囊、整段相同的入场动画。当前页面**没有**这些。

## 设计 token

| 角色 | 值 |
|---|---|
| 纸面底色 | `--paper #F4F1E8`，浅纸 `--paper-3 #FBF9F3`，深纸 `--paper-2 #ECE7D9` |
| 墨色文字 | `--ink #171713`；次级 `--muted #5E5B52`；弱化 `--faint #8A8578` |
| 发丝线 | `--line #CEC6B3`；强调线用 `--ink` |
| 强调蓝 | `--blue #174EA6`；深蓝 `--blue-ink #0E3A82` |
| 分类浅底 | `--sand #EADFC3` / `--lav #E3DDEF` / `--sage #DDE7DA` / `--sky #D9E4F2` |
| 西文/数字 | **Space Grotesk** 400/500/700（本地 `docs/assets/fonts/*.woff2`，SIL OFL 1.1） |
| 中文 | 系统字体栈：`Microsoft YaHei UI / Microsoft YaHei / PingFang SC / Noto Sans SC` |
| 元数据 | 等宽：`ui-monospace / Cascadia Mono / Consolas` |
| 圆角 | 按钮与截图框 `2px`（近直角，印刷感）；无大圆角胶囊 |
| 深度 | 硬偏移阴影：按钮 `4px 4px 0 ink`；标本框 `12px 12px 0 #DCD4C1`；无模糊投影 |

## 版式

- 容器：`min(calc(100% - 56px), 1180px)`；移动端左右 16px。
- 顶栏：粘性，底部 1px 墨线；品牌 logo + 5 个等宽小导航 + GitHub + 墨色下载按钮；≤860px 折叠为「目录」按钮下拉。
- 首屏：左 7 / 右 5 两列——大标题 + 导语 + 钴蓝下载按钮 + 规格栏；右侧「标本框」截图（顶栏 FIG. 01 / 尺寸 / 耗时），硬阴影。
- 账本带：4 个数字用 1px 竖线分隔（4.4 MB / 10.6 MB / 168 / 558），不做成卡片。
- 各段以 `01 — WHY QLRUST` 这类等宽小标签开头；章节 `id` 锚点与导航一致。
- Why：左列粘性标题 + 说明，右列编号 01–06 的账本行（发丝线分隔），无图标。
- 预览：两列 CSS 砌体（`columns: 2`），每张图是 1px 墨框 + 等宽说明条；点击打开原生 `<dialog>` 灯箱。
- 格式：两列目录式分组框（彩底标题条 + 等宽扩展名列 + 说明），不用胶囊堆。
- 下载：整幅墨黑对比带（反白），左侧标题/事实，右侧纸色主按钮 + 链接 + SHA-256 复制框 + 安装命令。
- 性能：左列说明，右列三列表格（QLRust 加粗、对照 QuickLook 弱化），数字等宽对齐。
- FAQ：左列标题，右列编号 `<details>` 手风琴，发丝线分隔。
- 页脚：品牌 + 三列链接 + 低透明度大字 `QLRust` 水印。

## 状态与交互

- 截图灯箱：`<dialog>.showModal()`；按钮关闭、点遮罩关闭、原生 Esc；关闭时移除 `src`。
- 移动端目录：`aria-expanded` 同步，点链接后自动收起。
- 复制 SHA-256：`navigator.clipboard`，失败回退 `execCommand('copy')`；按钮短暂显示“已复制 ✓”。
- `:focus-visible` 蓝色 2px 外框；`prefers-reduced-motion` 下关闭全部过渡/滚动动画。
- 无整页滚动劫持、无自动轮播；悬停仅做 1–2px 位移与硬阴影加深。

## 响应式

- `>1020px`：首屏两列；Why/性能/FAQ/下载两列。
- `≤1020px`：首屏变单列（截图在下），其余两列变单列，左侧 sticky 取消。
- `≤860px`：主导航隐藏、显示「目录」；账本 2×2。
- `≤720px`：容器 16px 边距；预览砌体变单列；格式目录单列；feature-tag 隐藏；页脚两列。

2026-12-30 实测：1280×800 与 CDP 模拟 390×844 均无横向溢出（`documentElement.scrollWidth === innerWidth`）；灯箱打开/关闭、复制、移动目录开合均验证通过。

## 维护约定

- 版本号 / 下载文件大小 / SHA-256：同步更新 `docs/index.html`（hero 下载按钮、下载带、meta）、`README.md`、`docs/assets/og-image.png`（用 `_sitebuild/gen_og_light.py` 重新生成，脚本不入库）。
- 新截图放进 `docs/screenshots/`，在预览砌体里按 `.plate` 模板追加 `data-src` / `data-cap`。
- 字体文件在 `docs/assets/fonts/`，许可 `OFL.txt`；不要引入外部 CDN 字体/脚本（Pages 要完全离线可用）。
- 修改后至少回归：桌面 1280、移动 390（CDP 设备模拟，注意 Edge `--window-size` 最小布局宽度不是 390）、灯箱、复制按钮、移动目录。
