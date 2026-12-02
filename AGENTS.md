# AGENTS.md

winc —— Rust 写的原生代码编辑器：winit 管窗口，cpui-render 在 CPU 上做渲染。

本仓库是 [DEEIX-AI/Winc](https://github.com/DEEIX-AI/Winc) 的独立维护分支：`origin` 指向
`Creeper-of-Fire/Winc`，`upstream` 指向上游。上游对「Activity Bar」那条需求（issue #859）的回复是
「暂不计划更改外观」并关闭了它——外观相关的改动只在自己这边维护，不再往上游提 PR。

## 运行时数据

本仓库在 `small-tools` 下，遵守上级的约定：程序写出的配置、状态、日志一律留在程序目录内，
不写 `%APPDATA%`、`%LOCALAPPDATA%`。

winc 默认会写用户目录（配置在 `%APPDATA%\winc\config.json`，状态在 `%LOCALAPPDATA%\winc\state.json`），
**所以只能以便携模式运行**：程序目录里有 `data` 目录时，winc 才把配置和状态放在那里
（判定见 `crates/winc-config/src/files.rs` 的 `portable_dir`）。从 `target/release` 里跑起来时，
在同级建一个 `data` 目录即可。

## 界面改动前要知道的

- **卡片底色必须用 `surface`**：侧栏和编辑区的底色由 `view::base` 声明给渲染器
  （`renderer.base_next_frame`），渲染时是 surface 语义，壁纸透过卡片显出来。改成普通填充
  （`rect` / `rect_corners`）卡片就变成实色，壁纸契约被破坏——不能为了别的理由随手改掉。
- **卡片宽度不要动画式地变窄**：圆角是「先铺满矩形，再用窗口底色盖掉四角」实现的，而
  `cpui-render` 的 `Canvas::round_corners` 会把半径截到短边的一半。侧栏压窄到一定程度时圆角
  会被削掉，收起的一瞬间就会闪。要动侧栏，让它整块平移，别改宽度。
- 侧栏和编辑区两张卡片同色（`t.card`），中间的缝靠 `ISLAND_GAP`。改动它们相接的地方要想清楚
  圆角归谁：接缝处涂窗口底色会在另一张白卡上留下一道灰弧。
- 几何在 `crates/winc-app/src/layout.rs`，绘制在 `crates/winc-app/src/view.rs`，两边共用同一份矩形。
- 截图测试在 `crates/winc-app/src/app/snapshot/` 下，`WINC_SNAPSHOT_DIR` 指定输出目录。

## 分支

- `winc-custom` 是我们的主线，也是 `origin` 上唯一的分支，也是 fork 的默认分支；本地也不再留
  `dev` 分支，上游的进展直接看 `upstream/dev`
- 远端只保留 `winc-custom`：`dev`、`main`、`cla-signatures` 都是 fork 时复制来的上游快照，删掉不影响
  上游的 CLA 流程（签名记在**上游**仓库的 `cla-signatures` 分支上，fork 里的那份 workflow 有
  `github.repository == 'DEEIX-AI/Winc'` 的限制，永远不执行）
- 删掉 `origin/dev` 也堵住了误操作入口：GitHub 网页上的 Compare/Sync 功能作用对象正是 `dev`，
  在 GitHub 网页上点 merge 曾经误操作过一次
- **同步上游只走 rebase，不要 merge**（在 GitHub 网页上点 merge 曾经误操作过一次）：

  ```bash
  git fetch upstream
  git checkout winc-custom
  git rebase upstream/dev
  git push --force-with-lease origin winc-custom
  ```

  `pwsh scripts/sync-upstream.ps1` 是这串命令的封装，冲突时会停下来。
- 新功能从 `upstream/dev` 开分支，做完 rebase 进 `winc-custom`

## 写代码

- 注释和文档用中文，书面语，100 列换行；写「代码做什么、为什么」，不写「这次改了什么」
- 界面文案放 `crates/winc-i18n` 的 Fluent bundle，`en-US` 与 `zh-CN` 两份都要加
- 尽量不加新依赖：winc 对二进制体积和启动时间很敏感
- 提交标题按上游规范：`type: subject`，subject 只能用 ASCII
