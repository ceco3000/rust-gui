# rgui 分层架构重建 Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** 在保留 Git 元数据、远程连接、分支上游和既有提交历史的前提下清空旧项目内容，从零建立一个可编译、可测试、可离屏渲染的三层 Rust GUI 工作区，并交付基础绘制层、编译期宏语言层、独立组件包和 CPU/GPU 双后端垂直切片。

**Architecture:** 基础绘制层由 `rgui-graphics-core`、`rgui-graphics-cpu`、`rgui-graphics-gpu` 三个 Cargo package 组成；语言层由运行支撑包 `rgui-lang` 与过程宏包 `rgui-macros` 组成；每个 UI 组件都是 `components/` 下的独立 Cargo package，基础组件只依赖 `rgui-lang` 与 `rgui-graphics-core`，复合组件按无环向下 DAG 静态组合低层组件。`apps/rgui-vertical-slice` 显式选择 CPU 与 GPU 后端，离屏渲染同一显示列表并比较输出。

**Tech Stack:** Rust 2021 workspace、`syn`/`quote`/`proc-macro2`（仅过程宏编译期）、`trybuild` 编译失败测试、`wgpu` + WGSL、`pollster`、`cargo_metadata`、`png`（仅垂直切片产物写出）。

**Spec:** `openspec/changes/rebuild-layered-rgui/`

> 执行状态：已完成（验证证据见 docs/verification.md）

## Global Constraints

- 路由固定为 `Route: T3 | OpenSpec + Superpowers + ECC`；首次编辑 Rust 源码前必须加载 ECC 的 `rust-patterns`、`rust-testing`，安全审查阶段加载 `security-review`。
- 在最终 `delivery_approved` 通过前，禁止执行 `git commit`、`git push`、`git reset --hard`、历史改写、删除或改写 `origin`；只能创建和检查工作区改动。
- 清理旧项目时不得删除或改写 `.git/`、`.codex/`、`openspec/`，并必须保留本计划文件 `docs/superpowers/plans/2026-12-28-rebuild-layered-rgui.md`。删除前必须将本计划备份到仓库外临时目录，并通过 `trap` 保证正常退出或异常退出都会恢复计划文件；仅排除 `.git`、`.codex`、`openspec`，不得扩大排除范围或删除远程配置。
- `origin` 必须保持 `https://github.com/ceco3000/rust-gui.git`，`main` 必须保持 `remote=origin`、`merge=refs/heads/main`，清理前后 `HEAD` 提交号必须一致。
- 所有 Rust 包继承根 workspace 的 `edition = "2021"`、`version = "0.1.0"`、`rust-version = "1.85"`，并启用 `[workspace.lints.rust] unsafe_code = "deny"`；项目源码不得出现 `unsafe`。`bytemuck` 不使用 derive，也不实现自定义 `Pod`；GPU uniform 使用 `[f32; 20]` 普通数组配合安全的 `bytemuck::cast_slice(&uniform)` 传递字节；如任何依赖或转换方式会引入 `unsafe`，必须改为安全的逐字节打包方式。
- `rgui-graphics-core` 只提供共享模型、显示列表、离屏目标、后端 trait 与错误；`rgui-graphics-cpu` 和 `rgui-graphics-gpu` 只依赖 `rgui-graphics-core` 及各自实现依赖；三个基础 crate 不得依赖 `rgui-lang`、`rgui-macros`、组件或应用。
- `rgui-lang` 和所有组件只依赖 `rgui-graphics-core` 获取绘制类型，绝不依赖 `rgui-graphics-cpu` 或 `rgui-graphics-gpu`；只有应用显式依赖并选择 CPU/GPU 后端。
- 运行期硬禁止：JavaScript/CSS/HTML 解释器、运行期语法解析器、脚本引擎、动态执行器、JIT、tracing GC、GC 托管对象图、外部 VM 堆。禁用引擎包括但不限于 QuickJS、Boa、Rhai、Deno/V8、Lua、Wasmtime/Wasmer。
- `syn`、`quote`、`proc-macro2` 只能作为 `rgui-macros` 的编译期依赖；不得进入 `rgui-lang`、组件或应用的运行期依赖闭包。过程宏必须把 `view!`、`style!`、`script!` 展开为普通 Rust 表达式、结构、闭包或语句块。
- `rgui-lang`、组件和应用的状态由 Rust 所有权、借用和普通 Rust 分配管理；不得引入 GC 运行时或外部对象堆。
- 每个组件拥有独立 `Cargo.toml`、crate 根与测试，并加入根 workspace members。基础/叶子组件只允许 GUI 项目依赖 `rgui-lang` 与 `rgui-graphics-core`；复合组件允许依赖低层组件，但只能形成无环向下 DAG；任何组件不得依赖应用或具体绘制后端。
- CPU/GPU 后端的 `Frame` 统一输出尺寸一致、通道顺序为 RGBA8 的预乘 alpha 帧缓冲；实心区域颜色必须精确一致，圆角/边缘抗锯齿通道差不超过 `3`，透明和裁剪语义一致。
- GPU 显式请求失败时必须返回 `RenderError::GpuUnavailable(String)`，不得 panic、不得隐式回退 CPU；测试在无适配器时只允许捕获该错误并打印明确跳过原因。
- 首轮只做离屏渲染与事件函数测试；不实现原生窗口、系统事件循环、IME、剪贴板、完整文本排版、热重载或完整 HTML5/CSS3/ECMAScript 兼容。
- 所有文件修改使用 `apply_patch`；验证命令逐条记录真实退出码与输出，未通过不得勾选对应步骤，不得声称完成。

## File Map

- 根 `Cargo.toml`：workspace 成员、共享包字段、workspace 依赖与 lint 配置。
- `rgui-graphics-core/`：共享几何、颜色、裁剪、显示列表、离屏目标、帧、后端 trait、错误。
- `rgui-graphics-cpu/`：确定性 CPU 软件光栅化器与透明混合。
- `rgui-graphics-gpu/`：`wgpu` 离屏纹理渲染、WGSL 着色器、像素回读与不可用错误。
- `rgui-macros/`：`view!`、`style!`、`script!` 过程宏的解析、校验和代码生成。
- `rgui-lang/`：`ViewNode`、样式表、布局、`IntoViewChildren`、宏重导出和布局生成。
- `components/rgui-component-panel/`：基础 `Panel` 组件。
- `components/rgui-component-button/`：基础 `Button` 组件、状态与 `script!` 点击更新。
- `components/rgui-component-counter-card/`：组合 `Panel` 与 `Button` 的复合组件。
- `apps/rgui-vertical-slice/`：垂直切片应用、CPU/GPU 离屏渲染、PNG 产物与端到端测试。
- `tools/rgui-workspace-checks/`：跨包检查：CPU/GPU 一致性、组件 DAG 策略、运行期依赖禁令。
- `docs/`：架构、语言子集、组件开发指南、ECC 审查与一致性审计报告；`docs/superpowers/plans/` 保存本计划。

---

### Task 1: Git 保护基线与安全清理旧内容

**Files:**
- Create: `Cargo.toml`
- Create: `.gitignore`
- Create: `README.md`
- Delete: 除 `.git/`、`.codex/`、`openspec/` 与 `docs/superpowers/plans/2026-12-28-rebuild-layered-rgui.md` 外的全部旧仓库内容
- Preserve: `docs/superpowers/plans/2026-12-28-rebuild-layered-rgui.md`

**Interfaces:**
- Consumes: 当前 `main...origin/main` 仓库、远程 `origin`、既有 `HEAD`。
- Produces: 仅含 `.git/`、`.codex/`、`openspec/`、保留计划与新建根配置的空工作区；后续任务在此工作区添加 package。

- [x] **Step 1: 记录清理前 Git 基线并验证远程仍连接**

Run:

```bash
git rev-parse HEAD > /tmp/rgui-head-before.txt
git remote get-url origin
git config --get branch.main.remote
git config --get branch.main.merge
git status --short --branch
```

Expected: `origin` 输出 `https://github.com/ceco3000/rust-gui.git`；分支配置分别输出 `origin`、`refs/heads/main`；`HEAD` 写入 `/tmp/rgui-head-before.txt`。若任一不一致，停止并向用户报告，不得清理。

- [x] **Step 2: 先确认旧内容存在，建立清理前失败状态**

Run:

```bash
test -d rgui-core && test -d tools && test -d docs && test -f Cargo.toml
```

Expected: PASS，确认旧目录仍存在，清理尚未发生。

- [x] **Step 3: 在仓库外备份计划，再删除旧项目内容**

Run:

```bash
set -euo pipefail
plan_rel="docs/superpowers/plans/2026-12-28-rebuild-layered-rgui.md"
plan_backup="$(mktemp -d /tmp/rgui-plan-backup.XXXXXX)"
cp "$plan_rel" "$plan_backup/rebuild-plan.md"

restore_plan() {
  mkdir -p "$(dirname "$plan_rel")"
  cp "$plan_backup/rebuild-plan.md" "$plan_rel"
  rm -rf -- "$plan_backup"
}
trap restore_plan EXIT

for entry in .[!.]* *; do
  case "$entry" in
    .|..|.git|.codex|openspec) continue ;;
  esac
  [ -e "$entry" ] || continue
  rm -rf -- "$entry"
done
```

Expected: 命令退出码为 `0`；`.git/`、`.codex/`、`openspec/` 未被删除；`EXIT` trap 在正常或异常退出时都会将计划文件逐字节恢复到原路径，并清理 `/tmp` 备份目录。

- [x] **Step 4: 验证旧内容消失且 Git 元数据未受影响**

Run:

```bash
test ! -e rgui-core && test ! -e rgui-render && test ! -e tools && test ! -e tasks.md
test -d .git && test -d .codex && test -d openspec
test -f docs/superpowers/plans/2026-12-28-rebuild-layered-rgui.md
git rev-parse HEAD
git remote get-url origin
git config --get branch.main.remote
git config --get branch.main.merge
```

Expected: 三个 `test` 组合退出码均为 `0`；`HEAD` 与 `/tmp/rgui-head-before.txt` 一致；远程与上游配置仍为原值。

- [x] **Step 5: 创建根 workspace 配置、忽略规则和初始 README**

用 `apply_patch` 创建 `Cargo.toml`：

```toml
[workspace]
resolver = "2"
members = []

[workspace.package]
version = "0.1.0"
edition = "2021"
rust-version = "1.85"
publish = false

[workspace.dependencies]
trybuild = "1.0"
wgpu = "24.0"
pollster = "0.4"
bytemuck = "1.20"
cargo_metadata = "0.19"
serde_json = "1.0"
png = "0.17"

[workspace.lints.rust]
unsafe_code = "deny"
```

Task 1 的根 `Cargo.toml` 不预声明尚未存在的内部 path 依赖，`members` 保持为空；Task 2、3、4、5、8、9、10、11 每创建一个 package 时，再同步把对应 member 和内部 workspace dependency 加入根 manifest。`syn`、`quote`、`proc-macro2` 不在根 manifest 声明，只在 Task 5 创建的 `rgui-macros/Cargo.toml` 中声明，确保审计时可确认 `rgui-macros/Cargo.toml` 是唯一声明这三个依赖的 manifest。

`cargo_metadata` 固定为 `0.19` 以保持 `rust-version = "1.85"`；实现 Task 7/10 前必须依据锁定的 `cargo_metadata 0.19` 源码或 `cargo doc` 核对 `DependencyKind` 与名称字段 API，不得在未获批准时提高 MSRV。

创建 `.gitignore`：

```gitignore
/target/
/artifacts/renders/
.DS_Store
```

创建初始 `README.md`，仅写：

```markdown
# rgui

正在按分层架构重建的 Rust GUI 工作区，详细文档将在垂直切片完成后补充。
```

- [x] **Step 6: 验证空 workspace 可识别且 Git 仍完整**

Run:

```bash
cargo metadata --no-deps --format-version 1
test "$(git rev-parse HEAD)" = "$(cat /tmp/rgui-head-before.txt)"
git remote get-url origin
```

Expected: `cargo metadata` 返回合法 JSON 且退出码 `0`；`HEAD` 与清理前一致；远程 URL 不变。

### Task 2: 共享绘制契约 `rgui-graphics-core`

**Files:**
- Modify: `Cargo.toml`（加入 `rgui-graphics-core` member）
- Create: `rgui-graphics-core/Cargo.toml`
- Create: `rgui-graphics-core/src/lib.rs`
- Create: `rgui-graphics-core/src/color.rs`
- Create: `rgui-graphics-core/src/geometry.rs`
- Create: `rgui-graphics-core/src/display_list.rs`
- Create: `rgui-graphics-core/src/frame.rs`
- Create: `rgui-graphics-core/src/backend.rs`
- Create: `rgui-graphics-core/src/error.rs`
- Test: `rgui-graphics-core/tests/contract.rs`

**Interfaces:**
- Consumes: 根 workspace 公共配置。
- Produces: `Size`、`RenderTarget`、`Color`、`Rect`、`Clip`、`FillRect`、`StrokeRect`、`DrawCommand`、`DisplayList`、`Frame`、`RenderBackend`、`RenderError`，供 CPU、GPU、语言层、组件和应用使用。

- [x] **Step 1: 把 crate 加入 workspace 并写失败的契约测试**

修改 `Cargo.toml` 的 `members` 为 `["rgui-graphics-core"]`，并在 `[workspace.dependencies]` 加入 `rgui-graphics-core = { path = "rgui-graphics-core", version = "0.1.0" }`。用 `apply_patch` 创建 `rgui-graphics-core/Cargo.toml`：

```toml
[package]
name = "rgui-graphics-core"
description = "rgui 共享绘制模型、显示列表与后端契约"
version.workspace = true
edition.workspace = true
rust-version.workspace = true
publish.workspace = true

[lints]
workspace = true

[dependencies]
```

创建 `rgui-graphics-core/src/lib.rs` 为空壳，再创建 `rgui-graphics-core/tests/contract.rs`：

```rust
use rgui_graphics_core::{
    Color, DisplayList, Frame, Rect, RenderBackend, RenderError, RenderTarget, Size,
};

#[test]
fn display_list_records_target_clear_and_commands() {
    let target = RenderTarget::new(16, 12);
    let mut list = DisplayList::new(target, Color::TRANSPARENT);
    list.fill_rect(
        Rect::new(1.0, 2.0, 4.0, 3.0),
        Color::rgba(255, 0, 0, 255),
        2.0,
        None,
    );
    assert_eq!(list.target, target);
    assert_eq!(list.clear, Color::TRANSPARENT);
    assert_eq!(list.commands.len(), 1);
}

#[test]
fn display_list_can_replace_clear_color() {
    let mut list = DisplayList::new(RenderTarget::new(2, 2), Color::TRANSPARENT);
    list.set_clear(Color::rgb(1, 2, 3));
    assert_eq!(list.clear, Color::rgb(1, 2, 3));
}

#[test]
fn rect_reports_edges_and_intersection() {
    let rect = Rect::new(4.0, 5.0, 10.0, 20.0);
    assert_eq!(rect.right(), 14.0);
    assert_eq!(rect.bottom(), 25.0);
    assert!(rect.intersects(Rect::new(0.0, 0.0, 5.0, 6.0)));
    assert!(!rect.intersects(Rect::new(14.0, 5.0, 2.0, 2.0)));
}

#[test]
fn frame_exposes_rgba8_pixels_and_bounds_checks() {
    let target = RenderTarget::new(2, 1);
    let frame = Frame::from_pixels(target, vec![1, 2, 3, 4, 5, 6, 7, 8]).unwrap();
    assert_eq!(frame.pixel(0, 0), Some([1, 2, 3, 4]));
    assert_eq!(frame.pixel(1, 0), Some([5, 6, 7, 8]));
    assert_eq!(frame.pixel(2, 0), None);
    assert_eq!(Size::new(2, 1).pixel_count(), 2);
}

#[test]
fn gpu_unavailable_error_preserves_reason() {
    let error = RenderError::GpuUnavailable("no adapter".to_owned());
    assert!(error.to_string().contains("no adapter"));
}

#[test]
fn render_backend_is_object_safe() {
    struct Dummy;
    impl RenderBackend for Dummy {
        fn backend_name(&self) -> &'static str {
            "dummy"
        }
        fn render(&mut self, list: &DisplayList) -> Result<Frame, RenderError> {
            Frame::transparent(list.target)
        }
    }
    let mut backend: Box<dyn RenderBackend> = Box::new(Dummy);
    assert_eq!(backend.backend_name(), "dummy");
}
```

- [x] **Step 2: 运行测试确认当前失败**

Run: `cargo test -p rgui-graphics-core --test contract`
Expected: FAIL，编译错误指出 `rgui_graphics_core` 中缺少上述类型与方法。

- [x] **Step 3: 实现共享模型、显示列表、帧、trait 和错误**

实现以下公开 API，所有无副作用构造/查询方法添加 `#[must_use]`：

```rust
// color.rs
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Color {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub a: u8,
}

impl Color {
    pub const TRANSPARENT: Self = Self::rgba(0, 0, 0, 0);
    #[must_use]
    pub const fn rgba(r: u8, g: u8, b: u8, a: u8) -> Self { Self { r, g, b, a } }
    #[must_use]
    pub const fn rgb(r: u8, g: u8, b: u8) -> Self { Self::rgba(r, g, b, 255) }
}

// geometry.rs
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Size { pub width: u32, pub height: u32 }

impl Size {
    #[must_use]
    pub const fn new(width: u32, height: u32) -> Self { Self { width, height } }
    #[must_use]
    pub const fn pixel_count(self) -> usize { self.width as usize * self.height as usize }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct RenderTarget { pub size: Size }

impl RenderTarget {
    #[must_use]
    pub const fn new(width: u32, height: u32) -> Self { Self { size: Size::new(width, height) } }
    #[must_use]
    pub const fn size(self) -> Size { self.size }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rect { pub x: f32, pub y: f32, pub width: f32, pub height: f32 }

impl Rect {
    #[must_use]
    pub const fn new(x: f32, y: f32, width: f32, height: f32) -> Self { Self { x, y, width, height } }
    #[must_use]
    pub fn right(self) -> f32 { self.x + self.width }
    #[must_use]
    pub fn bottom(self) -> f32 { self.y + self.height }
    #[must_use]
    pub fn intersects(self, other: Self) -> bool {
        self.width > 0.0 && self.height > 0.0 && other.width > 0.0 && other.height > 0.0
            && self.x < other.right() && other.x < self.right()
            && self.y < other.bottom() && other.y < self.bottom()
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Clip { pub rect: Rect }

impl Clip {
    #[must_use]
    pub const fn new(rect: Rect) -> Self { Self { rect } }
}

// display_list.rs
#[derive(Debug, Clone, PartialEq)]
pub struct FillRect {
    pub rect: Rect,
    pub color: Color,
    pub corner_radius: f32,
    pub clip: Option<Clip>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct StrokeRect {
    pub rect: Rect,
    pub color: Color,
    pub stroke_width: f32,
    pub corner_radius: f32,
    pub clip: Option<Clip>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum DrawCommand {
    FillRect(FillRect),
    StrokeRect(StrokeRect),
}

#[derive(Debug, Clone, PartialEq)]
pub struct DisplayList {
    pub target: RenderTarget,
    pub clear: Color,
    pub commands: Vec<DrawCommand>,
}

impl DisplayList {
    #[must_use]
    pub fn new(target: RenderTarget, clear: Color) -> Self {
        Self { target, clear, commands: Vec::new() }
    }
    pub fn set_clear(&mut self, clear: Color) {
        self.clear = clear;
    }
    pub fn fill_rect(&mut self, rect: Rect, color: Color, corner_radius: f32, clip: Option<Clip>) {
        self.commands.push(DrawCommand::FillRect(FillRect { rect, color, corner_radius, clip }));
    }
    pub fn stroke_rect(&mut self, rect: Rect, color: Color, stroke_width: f32, corner_radius: f32, clip: Option<Clip>) {
        self.commands.push(DrawCommand::StrokeRect(StrokeRect { rect, color, stroke_width, corner_radius, clip }));
    }
}

// frame.rs
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Frame { pub target: RenderTarget, pub rgba8: Vec<u8> }

impl Frame {
    #[must_use]
    pub fn from_pixels(target: RenderTarget, rgba8: Vec<u8>) -> Result<Self, RenderError> {
        if target.size.width == 0 || target.size.height == 0 {
            return Err(RenderError::InvalidDisplayList("target dimensions must be non-zero".to_owned()));
        }
        if rgba8.len() != target.size.pixel_count() * 4 {
            return Err(RenderError::InvalidDisplayList(format!(
                "expected {} bytes, got {}",
                target.size.pixel_count() * 4,
                rgba8.len()
            )));
        }
        Ok(Self { target, rgba8 })
    }
    #[must_use]
    pub fn transparent(target: RenderTarget) -> Result<Self, RenderError> {
        Self::from_pixels(target, vec![0; target.size.pixel_count() * 4])
    }
    #[must_use]
    pub fn pixel(&self, x: u32, y: u32) -> Option<[u8; 4]> {
        if x >= self.target.size.width || y >= self.target.size.height { return None; }
        let offset = (y as usize * self.target.size.width as usize + x as usize) * 4;
        Some([self.rgba8[offset], self.rgba8[offset + 1], self.rgba8[offset + 2], self.rgba8[offset + 3]])
    }
}

// backend.rs + error.rs 的核心签名
pub trait RenderBackend {
    fn backend_name(&self) -> &'static str;
    fn render(&mut self, display_list: &DisplayList) -> Result<Frame, RenderError>;
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RenderError {
    GpuUnavailable(String),
    InvalidDisplayList(String),
    Backend(String),
}
```

`lib.rs` 重导出所有公开类型。`RenderError` 手工实现 `Display` 与 `std::error::Error`，不得引入 `unsafe`。

- [x] **Step 4: 运行核心测试并修复至通过**

Run: `cargo test -p rgui-graphics-core --all-features`
Expected: PASS，6 个测试通过，0 warnings；`DisplayList::set_clear` 可将默认清屏色更新为应用指定的颜色。

- [x] **Step 5: 检查格式与 Clippy**

Run:

```bash
cargo fmt -p rgui-graphics-core -- --check
cargo clippy -p rgui-graphics-core --all-targets --all-features -- -D warnings
```

Expected: 两条命令退出码均为 `0`。

### Task 3: CPU 离屏后端 `rgui-graphics-cpu`

**Files:**
- Modify: `Cargo.toml`（加入 `rgui-graphics-cpu` member）
- Create: `rgui-graphics-cpu/Cargo.toml`
- Create: `rgui-graphics-cpu/src/lib.rs`
- Create: `rgui-graphics-cpu/src/raster.rs`
- Test: `rgui-graphics-cpu/tests/cpu_renderer.rs`

**Interfaces:**
- Consumes: `rgui_graphics_core::{Clip, Color, DisplayList, DrawCommand, Frame, Rect, RenderBackend, RenderError, RenderTarget}`。
- Produces: `CpuRenderer::new() -> Self`，实现 `RenderBackend`，`backend_name()` 返回 `"cpu-software"`；输出预乘 RGBA8。

- [x] **Step 1: 写失败的 CPU 像素测试**

在 `Cargo.toml` 的 `members` 加入 `"rgui-graphics-cpu"`，并在 `[workspace.dependencies]` 加入 `rgui-graphics-cpu = { path = "rgui-graphics-cpu", version = "0.1.0" }`。创建 `rgui-graphics-cpu/Cargo.toml`，`dependencies` 仅含 `rgui-graphics-core.workspace = true`。创建 `tests/cpu_renderer.rs`：

```rust
use rgui_graphics_core::{Clip, Color, DisplayList, Rect, RenderBackend, RenderError, RenderTarget};
use rgui_graphics_cpu::CpuRenderer;

#[test]
fn clear_and_opaque_fill_are_deterministic() {
    let target = RenderTarget::new(4, 4);
    let mut list = DisplayList::new(target, Color::rgb(10, 20, 30));
    list.fill_rect(Rect::new(1.0, 1.0, 2.0, 2.0), Color::rgb(200, 100, 50), 0.0, None);
    let mut renderer = CpuRenderer::new();
    let first = renderer.render(&list).unwrap();
    let second = renderer.render(&list).unwrap();
    assert_eq!(first, second);
    assert_eq!(first.pixel(0, 0), Some([10, 20, 30, 255]));
    assert_eq!(first.pixel(1, 1), Some([200, 100, 50, 255]));
}

#[test]
fn clip_limits_fill_to_intersection() {
    let target = RenderTarget::new(4, 4);
    let mut list = DisplayList::new(target, Color::TRANSPARENT);
    list.fill_rect(
        Rect::new(0.0, 0.0, 4.0, 4.0),
        Color::rgb(255, 0, 0),
        0.0,
        Some(Clip::new(Rect::new(1.0, 1.0, 2.0, 2.0))),
    );
    let mut renderer = CpuRenderer::new();
    let frame = renderer.render(&list).unwrap();
    assert_eq!(frame.pixel(0, 0), Some([0, 0, 0, 0]));
    assert_eq!(frame.pixel(1, 1), Some([255, 0, 0, 255]));
    assert_eq!(frame.pixel(3, 3), Some([0, 0, 0, 0]));
}

#[test]
fn source_over_blending_writes_premultiplied_rgba8() {
    let target = RenderTarget::new(1, 1);
    let mut list = DisplayList::new(target, Color::TRANSPARENT);
    list.fill_rect(Rect::new(0.0, 0.0, 1.0, 1.0), Color::rgba(255, 0, 0, 128), 0.0, None);
    let mut renderer = CpuRenderer::new();
    let frame = renderer.render(&list).unwrap();
    assert_eq!(frame.pixel(0, 0), Some([128, 0, 0, 128]));
}

#[test]
fn rounded_corner_clears_corner_pixel_and_keeps_center() {
    let target = RenderTarget::new(10, 10);
    let mut list = DisplayList::new(target, Color::TRANSPARENT);
    list.fill_rect(Rect::new(0.0, 0.0, 10.0, 10.0), Color::rgb(0, 255, 0), 5.0, None);
    let mut renderer = CpuRenderer::new();
    let frame = renderer.render(&list).unwrap();
    assert_eq!(frame.pixel(0, 0), Some([0, 0, 0, 0]));
    assert_eq!(frame.pixel(5, 5), Some([0, 255, 0, 255]));
}

#[test]
fn stroke_draws_border_not_center() {
    let target = RenderTarget::new(6, 6);
    let mut list = DisplayList::new(target, Color::TRANSPARENT);
    list.stroke_rect(Rect::new(0.0, 0.0, 6.0, 6.0), Color::rgb(0, 0, 255), 1.0, 0.0, None);
    let mut renderer = CpuRenderer::new();
    let frame = renderer.render(&list).unwrap();
    assert_eq!(frame.pixel(0, 0), Some([0, 0, 255, 255]));
    assert_eq!(frame.pixel(3, 3), Some([0, 0, 0, 0]));
}

#[test]
fn zero_sized_target_is_explicit_invalid_display_list_error() {
    let list = DisplayList::new(RenderTarget::new(0, 10), Color::TRANSPARENT);
    let mut renderer = CpuRenderer::new();
    let error = renderer.render(&list).unwrap_err();
    assert!(matches!(error, RenderError::InvalidDisplayList(_)));
}
```

- [x] **Step 2: 运行测试确认失败**

Run: `cargo test -p rgui-graphics-cpu --test cpu_renderer`
Expected: FAIL，提示无法找到 `rgui_graphics_cpu::CpuRenderer`。

- [x] **Step 3: 实现确定性 CPU 光栅化与预乘混合**

实现规则：

1. `render` 先校验目标宽高非零，分配 `width * height * 4` 字节并以 `list.clear` 的预乘颜色填满。
2. 命令顺序执行；裁剪矩形先转成像素边界 `[floor(x0), ceil(x1))` 并与目标相交，CPU 与 GPU scissor 使用同一边界。
3. 每个像素采样中心 `(x as f32 + 0.5, y as f32 + 0.5)`，圆角矩形有符号距离为：

```rust
fn rounded_box_coverage(px: f32, py: f32, rect: Rect, radius: f32) -> f32 {
    if rect.width <= 0.0 || rect.height <= 0.0 { return 0.0; }
    let half = (rect.width * 0.5, rect.height * 0.5);
    let center = (rect.x + half.0, rect.y + half.1);
    let radius = radius.max(0.0).min(half.0).min(half.1);
    let qx = (px - center.0).abs() - (half.0 - radius);
    let qy = (py - center.1).abs() - (half.1 - radius);
    let outside = (qx.max(0.0).powi(2) + qy.max(0.0).powi(2)).sqrt();
    let signed_distance = qx.max(qy).min(0.0) + outside - radius;
    (0.5 - signed_distance).clamp(0.0, 1.0)
}
```

4. `FillRect` 使用上述 coverage；`StrokeRect` 的 coverage 为外框 coverage 乘以 `1.0 - inner_coverage`，内框为 `rect` 四边各内缩 `stroke_width`，内圆角为 `(corner_radius - stroke_width).max(0.0)`。
5. 预乘混合公式：`src_a = color.a as f32 / 255.0 * coverage`；每个输出颜色通道先计算 `value = src_channel as f32 * src_a + dst_channel as f32 * (1.0 - src_a)`，alpha 通道计算 `value = 255.0 * src_a + dst_alpha as f32 * (1.0 - src_a)`，再以 `value.round().clamp(0.0, 255.0) as u8` 写回。`coverage <= 0.0` 跳过。
6. 所有中间计算使用 `f32`；写回前必须调用浮点数的 `f32::round()`，随后 `clamp(0.0, 255.0)` 并转换为 `u8`，不得写成不存在的 `u8::round`；不引入线程池或全局可变状态，保证同输入字节完全一致。

- [x] **Step 4: 运行 CPU 测试、格式和 Clippy**

Run:

```bash
cargo test -p rgui-graphics-cpu --all-features
cargo fmt -p rgui-graphics-cpu -- --check
cargo clippy -p rgui-graphics-cpu --all-targets --all-features -- -D warnings
```

Expected: 6 个测试通过，格式和 Clippy 退出码均为 `0`。

### Task 4: GPU 离屏后端、WGSL 与双后端一致性基线

**Files:**
- Modify: `Cargo.toml`（加入 `rgui-graphics-gpu`、`tools/rgui-workspace-checks` members）
- Create: `rgui-graphics-gpu/Cargo.toml`
- Create: `rgui-graphics-gpu/src/lib.rs`
- Create: `rgui-graphics-gpu/src/shader.wgsl`
- Create: `tools/rgui-workspace-checks/Cargo.toml`
- Create: `tools/rgui-workspace-checks/src/lib.rs`
- Test: `rgui-graphics-gpu/tests/gpu_backend.rs`
- Test: `tools/rgui-workspace-checks/tests/render_consistency.rs`

**Interfaces:**
- Consumes: `rgui-graphics-core` 的共享契约与 CPU crate 的测试输出。
- Produces: `GpuRenderer::new() -> Result<Self, RenderError>`，实现 `RenderBackend`，`backend_name()` 返回 `"gpu-wgpu"`；`tools/rgui-workspace-checks` 提供跨后端回归测试容器。

- [x] **Step 1: 写 GPU 显式不可用测试与 CPU/GPU 一致性测试**

在 `Cargo.toml` 的 `members` 加入 `"rgui-graphics-gpu"`、`"tools/rgui-workspace-checks"`，并在 `[workspace.dependencies]` 加入 `rgui-graphics-gpu = { path = "rgui-graphics-gpu", version = "0.1.0" }`。`rgui-graphics-gpu/Cargo.toml` 的 `dependencies` 仅有 `rgui-graphics-core.workspace = true`、`wgpu.workspace = true`、`pollster.workspace = true`、`bytemuck.workspace = true`。创建 `rgui-graphics-gpu/tests/gpu_backend.rs`：

```rust
use rgui_graphics_core::{Color, DisplayList, Rect, RenderBackend, RenderError, RenderTarget};
use rgui_graphics_gpu::GpuRenderer;

#[test]
fn gpu_renders_or_returns_explicit_unavailable_error() {
    let target = RenderTarget::new(8, 8);
    let mut list = DisplayList::new(target, Color::rgb(1, 2, 3));
    list.fill_rect(Rect::new(2.0, 2.0, 4.0, 4.0), Color::rgb(0, 255, 0), 1.0, None);
    match GpuRenderer::new() {
        Ok(mut renderer) => {
            assert_eq!(renderer.backend_name(), "gpu-wgpu");
            let frame = renderer.render(&list).unwrap();
            assert_eq!(frame.target, target);
            assert_eq!(frame.pixel(4, 4), Some([0, 255, 0, 255]));
        }
        Err(RenderError::GpuUnavailable(reason)) => {
            assert!(!reason.trim().is_empty());
            eprintln!("SKIP GPU render: explicit GpuUnavailable: {reason}");
        }
        Err(other) => panic!("unexpected GPU initialization error: {other}"),
    }
}

```

不在公开 API 中提供任何测试专用 GPU 适配器注入入口。错误映射使用 `rgui-graphics-gpu/src/lib.rs` 内部的私有纯函数，并在同文件的 `#[cfg(test)] mod tests` 中确定性验证：无适配器原因映射为 `RenderError::GpuUnavailable`，以及 `wgpu::DeviceType::Cpu` 被拒绝为 `GpuUnavailable`。真实集成测试只调用 `GpuRenderer::new()`：`Ok(renderer)` 必须实际渲染，`Err(RenderError::GpuUnavailable(reason))` 打印明确跳过原因，其他错误直接 panic。

创建 `tools/rgui-workspace-checks/Cargo.toml`：`[dependencies]` 使用 `cargo_metadata.workspace = true`、`serde_json.workspace = true`（供 `src/lib.rs` 的元数据审计辅助使用）；`[dev-dependencies]` 使用 `rgui-graphics-core`、`rgui-graphics-cpu`、`rgui-graphics-gpu`（仅由集成测试使用）。这个工具包不是任何组件或应用的依赖，不得出现在产品运行期依赖闭包中。创建 `tests/render_consistency.rs`：

```rust
use rgui_graphics_core::{Color, DisplayList, Rect, RenderBackend, RenderError, RenderTarget};
use rgui_graphics_cpu::CpuRenderer;
use rgui_graphics_gpu::GpuRenderer;

fn scene() -> DisplayList {
    let target = RenderTarget::new(64, 48);
    let mut list = DisplayList::new(target, Color::rgb(15, 23, 42));
    list.fill_rect(Rect::new(8.0, 8.0, 48.0, 32.0), Color::rgb(37, 99, 235), 8.0, None);
    list.stroke_rect(Rect::new(12.0, 12.0, 40.0, 24.0), Color::rgb(255, 255, 255), 2.0, 4.0, None);
    list
}

#[test]
fn cpu_and_gpu_match_on_solid_interiors_with_bounded_edge_difference() {
    let list = scene();
    let cpu = CpuRenderer::new().render(&list).unwrap();
    let mut gpu = match GpuRenderer::new() {
        Ok(renderer) => renderer,
        Err(RenderError::GpuUnavailable(reason)) => {
            eprintln!("SKIP GPU conformance: {reason}");
            return;
        }
        Err(other) => panic!("unexpected GPU error: {other}"),
    };
    let gpu_frame = gpu.render(&list).unwrap();
    assert_eq!(cpu.target, gpu_frame.target);
    assert_eq!(cpu.pixel(20, 20), gpu_frame.pixel(20, 20));
    assert_eq!(cpu.pixel(32, 24), gpu_frame.pixel(32, 24));
    let max_diff = cpu.rgba8.iter().zip(&gpu_frame.rgba8)
        .map(|(a, b)| a.abs_diff(*b))
        .max()
        .unwrap_or(0);
    assert!(max_diff <= 3, "max channel difference was {max_diff}");
}
```

- [x] **Step 2: 运行测试确认失败**

Run: `cargo test -p rgui-graphics-gpu -p rgui-workspace-checks`
Expected: FAIL，`GpuRenderer` 和共享检查包尚未实现。

- [x] **Step 3: 实现 wgpu 离屏渲染器与 WGSL**

实现前先依据锁定的 `wgpu = 24.0` 官方 API（优先 `cargo doc -p wgpu --no-deps` 或对应版本源码）核对 `Instance::new`、`request_adapter`、`request_device`、render pass、color attachment、`copy_texture_to_buffer`、`map_async`、`DeviceType` 及软件适配器判断的真实签名；不得臆造 API，也不得回退到 CPU 或软件适配器。实现以下结构：

1. `GpuRenderer` 保存 `wgpu::Device`、`wgpu::Queue`、渲染管线、bind group layout 和 uniform 尺寸。`new()` 通过 `pollster::block_on` 请求默认 wgpu 实例、`force_fallback_adapter: false` 的适配器与设备；适配器请求失败、设备请求失败，或 `adapter.get_info().device_type == wgpu::DeviceType::Cpu` 时，均返回带底层原因的 `RenderError::GpuUnavailable`，绝不回退到 CPU/软件适配器。内部私有映射函数负责无适配器/软件适配器原因到 `GpuUnavailable` 的确定性转换，不暴露 `pub` 测试 API。
2. 目标纹理格式 `wgpu::TextureFormat::Rgba8Unorm`，用途同时包含 `RENDER_ATTACHMENT | COPY_SRC`。`render` 拒绝零尺寸目标，使用 `list.clear` 预乘后的四通道浮点值作为 `LoadOp::Clear`。
3. 使用全屏三角形，不创建顶点缓冲。顶点着色器用 `vertex_index` 生成覆盖屏幕的三角形；片元着色器接收像素坐标，执行与 CPU 相同的圆角有符号距离和边框内外覆盖计算，裁剪使用每命令 scissor 的同一整数矩形，并输出 `vec4<f32>(color.rgb * alpha, alpha)`。
4. 一次 `render` 只创建一个 render pass：使用 `LoadOp::Clear` 清屏一次，再按命令顺序设置 scissor 并绘制全屏三角形。颜色与 alpha 都使用 `src = One`、`dst = OneMinusSrcAlpha`，使 GPU 直接产出预乘 RGBA8。每条命令创建一个 80 字节 uniform buffer 与 bind group，在提交前把 `viewport`、`rect`、`color`、`shape(radius, stroke_width, stroke_flag, 0)`、`clip(x0,y0,x1,y1)` 五个 `vec4<f32>` 写成 `[f32; 20]`，再用安全的 `bytemuck::cast_slice(&uniform)` 调用 `queue.write_buffer`；不自定义 `Pod`、不使用 derive、不写 `unsafe`。
5. `copy_texture_to_buffer` 使用 256 字节对齐的 `bytes_per_row`；按锁定的 `wgpu = 24.0` API 调用 `map_async` 并等待映射完成，仅把每行有效 `width * 4` 字节复制到连续 `Vec<u8>`，校验长度为 `width * height * 4`，返回 `Frame::from_pixels`。
6. `backend_name()` 返回 `"gpu-wgpu"`。实现过程中只允许按锁定的 `wgpu = 24.0` 官方 API 调整调用签名，不改变 `RenderBackend` 契约。

WGSL 的核心覆盖函数固定为：

```wgsl
fn rounded_box_coverage(p: vec2<f32>, rect: vec4<f32>, radius_in: f32) -> f32 {
    if (rect.z <= 0.0 || rect.w <= 0.0) { return 0.0; }
    let half_size = rect.zw * 0.5;
    let center = rect.xy + half_size;
    let radius = clamp(radius_in, 0.0, min(half_size.x, half_size.y));
    let q = abs(p - center) - (half_size - vec2<f32>(radius));
    let outside = length(max(q, vec2<f32>(0.0)));
    let signed_distance = min(max(q.x, q.y), 0.0) + outside - radius;
    return clamp(0.5 - signed_distance, 0.0, 1.0);
}
```

- [x] **Step 4: 运行 GPU 与一致性测试**

Run:

```bash
cargo test -p rgui-graphics-gpu --all-features
cargo test -p rgui-workspace-checks --test render_consistency --all-features
```

Expected: 可用 GPU 时真实渲染并 PASS；无 GPU 时集成测试打印明确 `GpuUnavailable` 原因且不 panic；`rgui-graphics-gpu` 内部私有错误映射单测确定性 PASS。

- [x] **Step 5: 检查基础层依赖方向与格式**

Run:

```bash
cargo tree -p rgui-graphics-core
cargo tree -p rgui-graphics-cpu
cargo fmt -p rgui-graphics-core -p rgui-graphics-cpu -p rgui-graphics-gpu -p rgui-workspace-checks -- --check
cargo clippy -p rgui-graphics-core -p rgui-graphics-cpu -p rgui-graphics-gpu -p rgui-workspace-checks --all-targets --all-features -- -D warnings
```

Expected: `cargo tree` 中三个基础 crate 不包含 `rgui-lang`、`rgui-macros`、任何组件或应用；格式与 Clippy 退出码为 `0`。

### Task 5: 语言运行层 `rgui-lang` 与 `style!` 宏

**Files:**
- Modify: `Cargo.toml`（加入 `rgui-macros`、`rgui-lang` members）
- Create: `rgui-macros/Cargo.toml`
- Create: `rgui-macros/src/lib.rs`
- Create: `rgui-macros/src/css.rs`
- Create: `rgui-lang/Cargo.toml`
- Create: `rgui-lang/src/lib.rs`
- Create: `rgui-lang/src/view.rs`
- Create: `rgui-lang/src/style.rs`
- Create: `rgui-lang/tests/style_macro.rs`

**Interfaces:**
- Consumes: `rgui-graphics-core::{Color, ...}`。
- Produces: `rgui_lang` 最终统一重导出 `pub use rgui_macros::{script, style, view};`（Task 5 先实现并重导出 `style`，Task 6/7 分别补齐 `view`/`script`）；`Tag`、`ViewNode<M>`、`EventBinding<M>`、`IntoViewChildren<M>`、`SelectorPart`、`Selector`、`AncestorQuery`、`StyleQuery`、`FlexDirection`、`Style`、`StyleRule`、`StyleSheet`。

- [x] **Step 1: 写失败的样式宏与样式表合并测试**

在根 `Cargo.toml` 的 `members` 加入 `"rgui-macros"`、`"rgui-lang"`，并在 `[workspace.dependencies]` 加入 `rgui-macros = { path = "rgui-macros", version = "0.1.0" }` 与 `rgui-lang = { path = "rgui-lang", version = "0.1.0" }`。`rgui-macros/Cargo.toml` 必须设置 `[lib] proc-macro = true`，且只允许依赖 `syn`、`quote`、`proc-macro2`（这三个依赖只在 `rgui-macros` manifest 中声明，不加入根 workspace 依赖）：

```toml
[package]
name = "rgui-macros"
description = "rgui 宏语言过程宏：view!、style! 与 script! 的编译期解析和代码生成"
version.workspace = true
edition.workspace = true
rust-version.workspace = true
publish.workspace = true

[lib]
proc-macro = true

[lints]
workspace = true

[dependencies]
proc-macro2 = "1.0"
quote = "1.0"
syn = { version = "2.0", features = ["full", "visit"] }
```

`rgui-lang/Cargo.toml` 仅允许正常依赖 `rgui-graphics-core` 与 `rgui-macros`，并增加编译测试依赖 `trybuild.workspace = true`：

```toml
[package]
name = "rgui-lang"
description = "rgui 宏语言运行支撑、视图模型与布局"
version.workspace = true
edition.workspace = true
rust-version.workspace = true
publish.workspace = true

[lints]
workspace = true

[dependencies]
rgui-graphics-core.workspace = true
rgui-macros.workspace = true

[dev-dependencies]
trybuild.workspace = true
```

创建 `rgui-lang/tests/style_macro.rs`：

```rust
use rgui_lang::{style, StyleSheet};

#[test]
fn style_macro_builds_ordered_typed_rules() {
    let sheet = style! { "
        .rgui-button { width: 180px; height: 44px; background-color: #2563eb; border-radius: 8px; }
        #primary { background-color: #16a34a; }
        Column .rgui-button-active { border-width: 2px; border-color: #ffffff; }
    " };
    assert_eq!(sheet.rules().len(), 3);
    let rule = &sheet.rules()[0];
    assert_eq!(
        rule.selector.segments[0][0],
        rgui_lang::SelectorPart::Class("rgui-button".into())
    );
    assert_eq!(rule.style.width, Some(180.0));
    assert_eq!(rule.style.background_color, Some(rgui_graphics_core::Color::rgb(37, 99, 235)));
    assert_eq!(rule.style.border_radius, Some(8.0));
}

#[test]
fn later_matching_rule_overrides_earlier_fields() {
    let a = style! { ".base { width: 10px; height: 20px; background-color: #112233; }" };
    let b = style! { ".active { background-color: #445566; }" };
    let merged = StyleSheet::merge([a, b]);
    let resolved = merged.resolve(&rgui_lang::StyleQuery {
        tag: rgui_lang::Tag::Button,
        id: None,
        classes: &["base", "active"],
        ancestors: &[],
    });
    assert_eq!(resolved.width, Some(10.0));
    assert_eq!(resolved.height, Some(20.0));
    assert_eq!(resolved.background_color, Some(rgui_graphics_core::Color::rgb(68, 85, 102)));
}

#[test]
fn descendant_selector_matches_ancestor_chain() {
    let sheet = style! { "Column .active { background-color: #16a34a; }" };
    let matched = sheet.resolve(&rgui_lang::StyleQuery {
        tag: rgui_lang::Tag::Button,
        id: None,
        classes: &["active"],
        ancestors: &[rgui_lang::AncestorQuery {
            tag: rgui_lang::Tag::Column,
            id: None,
            classes: &[],
        }],
    });
    assert_eq!(
        matched.background_color,
        Some(rgui_graphics_core::Color::rgb(22, 163, 74))
    );

    let unmatched = sheet.resolve(&rgui_lang::StyleQuery {
        tag: rgui_lang::Tag::Button,
        id: None,
        classes: &["active"],
        ancestors: &[],
    });
    assert_eq!(unmatched.background_color, None);
}
```

- [x] **Step 2: 运行测试确认失败**

Run: `cargo test -p rgui-lang --test style_macro`
Expected: FAIL，缺少 `style` 宏与样式类型。

- [x] **Step 3: 实现运行层数据结构与 `style!` 编译期 CSS 解析**

`rgui-lang` 中实现：

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Tag { Column, Row, Panel, Label, Button }

#[derive(Debug, Clone, PartialEq)]
pub struct EventBinding<M> { pub name: &'static str, pub message: M }

#[derive(Debug, Clone, PartialEq)]
pub struct ViewNode<M> {
    pub tag: Tag,
    pub classes: Vec<String>,
    pub id: Option<String>,
    pub label: Option<String>,
    pub events: Vec<EventBinding<M>>,
    pub children: Vec<ViewNode<M>>,
}

pub trait IntoViewChildren<M> {
    fn into_children(self) -> Vec<ViewNode<M>>;
}
impl<M> IntoViewChildren<M> for ViewNode<M> {
    fn into_children(self) -> Vec<ViewNode<M>> { vec![self] }
}
impl<M> IntoViewChildren<M> for Vec<ViewNode<M>> {
    fn into_children(self) -> Vec<ViewNode<M>> { self }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SelectorPart { Tag(Tag), Id(String), Class(String) }

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Selector {
    pub segments: Vec<Vec<SelectorPart>>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FlexDirection { Row, Column }

impl Default for FlexDirection {
    fn default() -> Self { Self::Column }
}

impl Tag {
    #[must_use]
    pub const fn default_flex_direction(self) -> FlexDirection {
        match self {
            Self::Row => FlexDirection::Row,
            Self::Column | Self::Panel | Self::Label | Self::Button => FlexDirection::Column,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AncestorQuery<'a> {
    pub tag: Tag,
    pub id: Option<&'a str>,
    pub classes: &'a [&'a str],
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StyleQuery<'a> {
    pub tag: Tag,
    pub id: Option<&'a str>,
    pub classes: &'a [&'a str],
    pub ancestors: &'a [AncestorQuery<'a>],
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Style {
    pub display_flex: Option<bool>,
    pub flex_direction: Option<FlexDirection>,
    pub gap: Option<f32>,
    pub padding: Option<f32>,
    pub width: Option<f32>,
    pub height: Option<f32>,
    pub background_color: Option<Color>,
    pub border_color: Option<Color>,
    pub border_width: Option<f32>,
    pub border_radius: Option<f32>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct StyleRule { pub selector: Selector, pub style: Style }

#[derive(Debug, Clone, Default, PartialEq)]
pub struct StyleSheet { rules: Vec<StyleRule> }

impl StyleSheet {
    #[must_use]
    pub fn new(rules: Vec<StyleRule>) -> Self { Self { rules } }
    #[must_use]
    pub fn rules(&self) -> &[StyleRule] { &self.rules }
    #[must_use]
    pub fn merge<I: IntoIterator<Item = Self>>(sheets: I) -> Self {
        Self { rules: sheets.into_iter().flat_map(|sheet| sheet.rules).collect() }
    }
    #[must_use]
    pub fn resolve(&self, query: &StyleQuery<'_>) -> Style {
        let mut resolved = Style::default();
        for rule in &self.rules {
            if rule.selector.matches(query) {
                resolved.apply_over(&rule.style);
            }
        }
        resolved
    }
}

impl Style {
    fn apply_over(&mut self, other: &Self) {
        if other.display_flex.is_some() {
            self.display_flex = other.display_flex;
        }
        if other.flex_direction.is_some() {
            self.flex_direction = other.flex_direction;
        }
        if other.gap.is_some() {
            self.gap = other.gap;
        }
        if other.padding.is_some() {
            self.padding = other.padding;
        }
        if other.width.is_some() {
            self.width = other.width;
        }
        if other.height.is_some() {
            self.height = other.height;
        }
        if other.background_color.is_some() {
            self.background_color = other.background_color;
        }
        if other.border_color.is_some() {
            self.border_color = other.border_color;
        }
        if other.border_width.is_some() {
            self.border_width = other.border_width;
        }
        if other.border_radius.is_some() {
            self.border_radius = other.border_radius;
        }
    }
}

impl Selector {
    fn matches(&self, query: &StyleQuery<'_>) -> bool {
        let Some((current, ancestor_segments)) = self.segments.split_last() else {
            return false;
        };
        if !selector_segment_matches(current, query.tag, query.id, query.classes) {
            return false;
        }
        if ancestor_segments.len() > query.ancestors.len() {
            return false;
        }
        let mut nearest_to_farthest = query.ancestors.iter().rev();
        for segment in ancestor_segments.iter().rev() {
            let Some(ancestor) = nearest_to_farthest.next() else {
                return false;
            };
            if !selector_segment_matches(segment, ancestor.tag, ancestor.id, ancestor.classes) {
                return false;
            }
        }
        true
    }
}

fn selector_segment_matches(
    parts: &[SelectorPart],
    tag: Tag,
    id: Option<&str>,
    classes: &[&str],
) -> bool {
    !parts.is_empty()
        && parts.iter().all(|part| match part {
            SelectorPart::Tag(expected) => *expected == tag,
            SelectorPart::Id(expected) => id == Some(expected.as_str()),
            SelectorPart::Class(expected) => classes
                .iter()
                .any(|class| *class == expected.as_str()),
        })
}
```

`rgui-macros/src/css.rs` 在编译期接收 `style!` 的字符串字面量并解析：

- 选择器支持类 `.name`、ID `#name`、标签 `Column|Row|Panel|Label|Button`；同一段内允许连续简单选择器组成复合段（如 `Button.active`），以空白分隔的多个段表示后代选择器（如 `Column .active`），解析后存入 `Selector.segments`；拒绝 `>+~*[]:,:()` 等不支持语法。
- 声明支持 `display`（仅 `flex`）、`flex-direction`（`row|column`）、`gap`、`padding`、`width`、`height`、`border-width`、`border-radius`、`background-color`、`border-color`。
- 长度只接受非负十进制数并可带 `px`；颜色只接受 `#rrggbb`、`#rrggbbaa` 或 `transparent`；其他属性、值、缺失分号、未闭合块返回带宏调用位置的 `syn::Error`。
- 宏生成 `rgui_lang::StyleSheet::new(vec![rgui_lang::StyleRule { selector: ..., style: rgui_lang::Style { ... } }])`；颜色展开为 `rgui_graphics_core::Color::rgba(...)` 常量调用。
- `Style` 的每个字段都保持 `Option<T>`，`Style::default()` 的所有字段都为 `None`；空值不得被伪造成 `0` 或 `false`。`FlexDirection` 默认只是数据结构默认值，布局解析时必须优先使用 `Style.flex_direction`，缺省时使用 `Tag::default_flex_direction()`：`Column` 默认自上而下，`Row` 默认自左向右，`Panel` 默认自上而下，`Label`/`Button` 无子布局。`display_flex` 缺省 `None`，`display: flex` 编译为 `Some(true)`，首轮不支持其它 `display` 值。
- `StyleSheet::resolve(&StyleQuery)` 必须按规则声明顺序逐条判断匹配，并对匹配规则执行**字段级覆盖**：先保留已有非 `None` 字段，再用当前匹配规则中非 `None` 的字段逐个覆盖，禁止用整条 `rule.style` 替换已解析结果。`StyleQuery<'a>` 统一使用 `tag: Tag`、`id: Option<&'a str>`、`classes: &'a [&'a str]`、`ancestors: &'a [AncestorQuery<'a>]`；`AncestorQuery<'a>` 统一使用 `tag: Tag`、`id: Option<&'a str>`、`classes: &'a [&'a str]`，避免自引用。
- 后代选择器匹配算法固定为：`Selector.segments` 为空时返回 `false`；最后一段必须匹配当前 `StyleQuery` 节点，段内所有简单选择器必须同时满足（标签相等、ID 相等、每个类都存在于当前节点类列表）。`StyleQuery.ancestors` 约定为根→父顺序；若前面段的数量大于 `query.ancestors.len()` 则返回 `false`。对前面各段从右向左遍历，同时从 `query.ancestors.iter().rev()` 取最近父节点向根方向逐个消费，每段必须匹配一个不同的祖先且不能复用同一祖先；任一简单选择器不满足即返回 `false`。`Column .active { background-color: #16a34a; }` 在祖先为 `Column`、当前节点为 `Button.active` 时必须解析为绿色 `#16a34a`。

- [x] **Step 4: 运行样式测试、格式与 Clippy**

Run:

```bash
cargo test -p rgui-lang --test style_macro --all-features
cargo test -p rgui-macros --all-features
cargo fmt -p rgui-macros -p rgui-lang -- --check
cargo clippy -p rgui-macros -p rgui-lang --all-targets --all-features -- -D warnings
```

Expected: 3 个样式测试通过，格式与 Clippy 退出码为 `0`。

### Task 6: `view!` 宏、视图构造与布局生成

**Files:**
- Modify: `rgui-macros/src/lib.rs`
- Create: `rgui-macros/src/view.rs`
- Modify: `rgui-lang/src/lib.rs`
- Create: `rgui-lang/src/layout.rs`
- Test: `rgui-lang/tests/view_macro.rs`
- Test: `rgui-lang/tests/layout.rs`
- Test: `rgui-lang/tests/compile_fail.rs`
- Create: `rgui-lang/tests/ui/pass/view_valid.rs`
- Create: `rgui-lang/tests/ui/pass/style_valid.rs`
- Create: `rgui-lang/tests/ui/fail/view_unknown_tag.rs`
- Create: `rgui-lang/tests/ui/fail/view_unknown_attr.rs`
- Create: `rgui-lang/tests/ui/fail/view_mismatched_close.rs`
- Create: `rgui-lang/tests/ui/fail/view_invalid_nesting.rs`
- Create: `rgui-lang/tests/ui/fail/style_unknown_property.rs`
- Create: `rgui-lang/tests/ui/fail/style_invalid_color.rs`
- Create: `rgui-lang/tests/ui/fail/style_unsupported_selector.rs`

**Interfaces:**
- Consumes: `rgui-lang` 的 `ViewNode`、`EventBinding`、`StyleSheet`、`Tag`。
- Produces: `view! { <Tag attr=value>...</Tag> }` 返回 `ViewNode<M>`；`build_display_list::<M>(&ViewNode<M>, &StyleSheet, RenderTarget) -> DisplayList` 执行确定性行列布局并生成绘制命令。

- [x] **Step 1: 写失败的视图宏、布局和编译失败测试**

`rgui-lang/tests/view_macro.rs`：

```rust
use rgui_graphics_core::Color;
use rgui_lang::{view, Tag, ViewNode};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Message { Activate }

#[test]
fn view_macro_builds_nested_typed_tree_and_event_binding() {
    let label = "Count: 0";
    let node: ViewNode<Message> = view! {
        <Column class="root" id="counter">
            <Panel class="surface">
                <Label class="value" label={label.to_owned()} />
                <Button class="action" label="Increment" on-click={Message::Activate} />
            </Panel>
        </Column>
    };
    assert_eq!(node.tag, Tag::Column);
    assert_eq!(node.id.as_deref(), Some("counter"));
    assert_eq!(node.classes, vec!["root"]);
    let panel = &node.children[0];
    assert_eq!(panel.tag, Tag::Panel);
    assert_eq!(panel.children[0].label.as_deref(), Some("Count: 0"));
    assert_eq!(panel.children[1].events[0].name, "click");
    assert_eq!(panel.children[1].events[0].message, Message::Activate);
}

#[test]
fn expression_slots_accept_single_node_and_vec() {
    let child: ViewNode<Message> = view! { <Label label="A" /> };
    let many = vec![child, view! { <Label label="B" /> }];
    let node: ViewNode<Message> = view! {
        <Column class="root">{many}</Column>
    };
    assert_eq!(node.children.len(), 2);
    assert_eq!(Color::rgb(1, 2, 3).a, 255);
}
```

布局测试固定几何语义：根节点使用 `target` 尺寸作为初始可用区域，显式 `width`/`height` 覆盖对应尺寸；交叉轴无显式尺寸时填满可用交叉轴，主轴无显式尺寸时取内边距加内容总尺寸；`Column` 从内边距顶部向下排列子节点，`Row` 从内边距左侧向右排列，`gap` 只插入相邻子节点之间；每个节点严格按“节点背景 `FillRect` → 节点边框 `StrokeRect` → 递归布局并绘制子节点”的顺序输出；所有坐标以目标像素左上角为原点。

`rgui-lang/tests/layout.rs` 固定使用以下几何断言，避免旧坐标与当前盒模型冲突：

```rust
use rgui_graphics_core::{Color, DrawCommand, Rect, RenderTarget};
use rgui_lang::{build_display_list, style, view, ViewNode};

#[test]
fn column_layout_geometry_matches_documented_box_model() {
    let sheet = style! { "
        .root { padding: 16px; background-color: #0f172a; }
        .panel { height: 168px; padding: 16px; gap: 12px; background-color: #111827; }
        .value { height: 24px; background-color: #e5e7eb; }
        .action { width: 180px; height: 44px; background-color: #2563eb; }
    " };
    let node: ViewNode<()> = view! {
        <Column class="root">
            <Panel class="panel">
                <Label class="value" label="Count: 0" />
                <Button class="action" label="Increment" />
            </Panel>
        </Column>
    };
    let list = build_display_list(&node, &sheet, RenderTarget::new(320, 200));
    let fills: Vec<_> = list
        .commands
        .iter()
        .filter_map(|command| match command {
            DrawCommand::FillRect(fill) => Some((fill.rect, fill.color)),
            _ => None,
        })
        .collect();
    assert_eq!(fills[0], (Rect::new(0.0, 0.0, 320.0, 200.0), Color::rgb(15, 23, 42)));
    assert_eq!(fills[1], (Rect::new(16.0, 16.0, 288.0, 168.0), Color::rgb(17, 24, 39)));
    assert_eq!(fills[2], (Rect::new(32.0, 32.0, 256.0, 24.0), Color::rgb(229, 231, 235)));
    assert_eq!(fills[3], (Rect::new(32.0, 68.0, 180.0, 44.0), Color::rgb(37, 99, 235)));
}
```

几何推导固定为：根 `Column` 占 `320x200`，背景为 `Rect::new(0.0, 0.0, 320.0, 200.0)`；根 `padding: 16px` 后内容区为 `(16.0, 16.0, 288.0, 168.0)`。Panel 在交叉轴填满为宽 `288px`，并在 `.panel` 中显式指定 `height: 168px`，所以 Panel 背景为 `Rect::new(16.0, 16.0, 288.0, 168.0)`；Panel 再内缩 `16px` 后内容区为 `(32.0, 32.0, 256.0, 136.0)`；Label 显式高度 `24px` 且交叉轴填满为 `(32.0, 32.0, 256.0, 24.0)`；相邻子节点 `gap: 12px` 使 Button 顶边为 `32 + 24 + 12 = 68`，最终 Button 为 `Rect::new(32.0, 68.0, 180.0, 44.0)`。Panel 高度来自显式 `height` 声明，不得改为省略高度后依赖内容推导。不得再断言旧的 `(4.0, 4.0, 312.0, 192.0)` 或 `(20.0, 52.0)`。

`rgui-lang/tests/compile_fail.rs`：

```rust
#[test]
fn invalid_view_and_style_inputs_fail_at_compile_time() {
    let tests = trybuild::TestCases::new();
    tests.pass("tests/ui/pass/*.rs");
    tests.compile_fail("tests/ui/fail/*.rs");
}
```

UI 样例内容与预期诊断固定如下；每个失败样例只包含一个非法点，不得用放宽诊断或删除断言通过测试：

| 样例 | 内容 | 预期诊断包含 |
|---|---|---|
| `pass/view_valid.rs` | `fn main() { let _: rgui_lang::ViewNode<()> = rgui_lang::view! { <Column class="root"><Panel class="surface"><Label label="A" /><Button label="B" on-click={()} /></Panel></Column> }; }` | 编译通过 |
| `pass/style_valid.rs` | `fn main() { let _ = rgui_lang::style! { ".root { display: flex; flex-direction: column; gap: 12px; padding: 16px; } #primary { width: 180px; height: 44px; background-color: #2563eb; border-radius: 8px; } Column .active { background-color: #16a34a; border-width: 2px; border-color: #ffffff; }" }; }` | 编译通过 |
| `fail/view_unknown_tag.rs` | `fn main() { let _ = rgui_lang::view! { <Canvas class="x" /> }; }` | `不支持的标签 'Canvas'` |
| `fail/view_unknown_attr.rs` | `fn main() { let _ = rgui_lang::view! { <Column data-role="x" /> }; }` | `不支持的属性 'data-role'` |
| `fail/view_mismatched_close.rs` | `fn main() { let _ = rgui_lang::view! { <Column><Row></Column></Row> }; }` | `闭合标签` |
| `fail/view_invalid_nesting.rs` | `fn main() { let _ = rgui_lang::view! { <Label label="A"><Label label="B" /></Label> }; }` | `不能包含子节点` |
| `fail/style_unknown_property.rs` | `fn main() { let _ = rgui_lang::style! { ".x { opacity: 1; }" }; }` | `不支持的 CSS 属性 'opacity'` |
| `fail/style_invalid_color.rs` | `fn main() { let _ = rgui_lang::style! { ".x { background-color: #12zzzz; }" }; }` | `非法颜色 '#12zzzz'` |
| `fail/style_unsupported_selector.rs` | `fn main() { let _ = rgui_lang::style! { ".x > .y { width: 1px; }" }; }` | `不支持的 CSS 选择器` |

- [x] **Step 2: 运行测试确认失败**

Run: `cargo test -p rgui-lang --test view_macro --test layout --test compile_fail`
Expected: FAIL，缺少 `view` 宏与布局实现；编译失败样例尚未建立预期诊断。

- [x] **Step 3: 实现 token 级 `view!` 解析、代码生成和 CSS 编译期错误**

在 `rgui-macros/src/view.rs` 中解析 `TokenStream`：

- 标签只允许 `Column`、`Row`、`Panel`、`Label`、`Button`；非法标签报错 `不支持的标签 '<name>'`。
- 属性只允许 `class`、`id`、`label`、`on-click`；属性名由单个 ident 或连字符连接的两个 ident 组合，非法属性报错 `不支持的属性 '<name>'`。属性值支持字符串字面量和 `{ RustExpr }` 组；字符串 `class` 用空白切分为多个类。
- `Label` 与 `Button` 必须提供 `label`，且不得含子元素；`Column`、`Row`、`Panel` 可包含子标签或 `{ expr }` 插槽；`</Tag>` 必须与开始标签完全一致，否则在闭合标签 span 报错。
- 生成表达式使用完全限定路径，例如：

```rust
rgui_lang::ViewNode::new(rgui_lang::Tag::Column)
    .class_str("root")
    .label_dynamic(label.to_owned())
    .event(rgui_lang::EventBinding { name: "click", message: Message::Activate })
    .extend_child(rgui_lang::IntoViewChildren::into_children(expr))
```

其中 `ViewNode::new` 不再写死 `ViewNode::<()>`，消息类型 `M` 由 `ViewNode<M>` 的预期类型或事件表达式推断；`new`、`class_str`、`class_dynamic`、`id`、`label_static`、`label_dynamic`、`event`、`extend_child` 全部返回更新后的 `Self` 并标注 `#[must_use]`。`class_str` 与 `class_dynamic` 都必须在运行期按空白拆分类名并追加到 `classes`（例如 `"rgui-button rgui-button-active"` 拆成两个类），不能只保存为单个字符串；`class_str` 接受静态 `&str`，`class_dynamic` 接受任意 `impl Into<String>` 动态类串。

同时让 `rgui-macros/src/css.rs` 的错误路径覆盖所有样式失败用例：未知属性报 `不支持的 CSS 属性 '<name>'`，非法颜色报 `非法颜色 '<value>'`，不支持的选择器符号或组合报 `不支持的 CSS 选择器`，且使用原 token 或字符串字面量 span；样式失败样例的预期诊断必须包含具体选择器、属性或值。

- [x] **Step 4: 实现 `rgui-lang/src/layout.rs` 行列布局**

实现：

```rust
#[must_use]
pub fn build_display_list<M>(
    root: &ViewNode<M>,
    sheet: &StyleSheet,
    target: RenderTarget,
) -> DisplayList
```

布局步骤固定为：

1. 为每个节点构造 `StyleQuery` 并调用 `StyleSheet::resolve` 解析样式；祖先列表从根到父累积，自身不包含在 `ancestors` 中。根节点 box 为 `Rect::new(0.0, 0.0, target.width as f32, target.height as f32)`，显式宽高覆盖对应尺寸；容器方向取 `style.flex_direction.or(Some(tag.default_flex_direction()))`。
2. 计算内边距后的内容区域；`Column` 从上到下、`Row` 从左到右递归布局，主轴按样式高度/宽度或内容总尺寸计算，交叉轴无显式尺寸时填满可用交叉轴；`gap` 只在相邻子节点之间插入，首尾不加；负或零尺寸节点不产生背景和边框命令但仍可继续布局其子节点。
3. 每个节点背景使用 `background_color` 生成 `FillRect`，边框使用 `border_width > 0.0 && border_color.is_some()` 生成 `StrokeRect`，圆角使用 `border_radius.unwrap_or(0.0)`。
4. 输出顺序固定为“节点背景 → 节点边框 → 递归子节点”；子节点内部同样遵守该顺序，因此不会出现先画完所有背景再画边框。使用 `DisplayList::new(target, Color::TRANSPARENT)` 作为初始列表，调用方在渲染前可自行设置 clear 或由应用生成 `Clear` 颜色；布局函数本身不创建清屏命令，`DisplayList` 的 `clear` 通过 `set_clear` 设置。

- [x] **Step 5: 生成并审查 trybuild 预期诊断**

Run: `TRYBUILD=overwrite cargo test -p rgui-lang --test compile_fail`
Expected: 为每个 `tests/ui/fail/*.rs` 生成对应 `.stderr`；逐个按上表核对诊断包含 `不支持的标签`、`不支持的属性`、`闭合标签`、`不能包含子节点`、`不支持的 CSS 属性`、`非法颜色` 或 `不支持的 CSS 选择器`，删除任何与预期消息不一致的自动生成文件并修改实现，而不是放宽测试；不得把 `TRYBUILD=overwrite` 当作验证通过。

- [x] **Step 6: 运行视图、布局、编译失败、格式与 Clippy 检查**

Run:

```bash
cargo test -p rgui-lang --all-features
cargo fmt -p rgui-macros -p rgui-lang -- --check
cargo clippy -p rgui-macros -p rgui-lang --all-targets --all-features -- -D warnings
```

Expected: 全部通过，包括本任务 7 个编译失败样例和 2 个通过样例（Task 7 将追加脚本样例并更新总计数）。

### Task 7: `script!` 静态行为宏与运行期动态能力禁令

**Files:**
- Modify: `rgui-macros/src/lib.rs`
- Create: `rgui-macros/src/script.rs`
- Modify: `rgui-lang/src/lib.rs`
- Create: `rgui-lang/tests/ui/pass/script_valid.rs`
- Create: `rgui-lang/tests/ui/fail/script_undeclared_identifier.rs`
- Create: `rgui-lang/tests/ui/fail/script_type_mismatch.rs`
- Create: `rgui-lang/tests/ui/fail/script_while_rejected.rs`
- Create: `rgui-lang/tests/ui/fail/script_eval_rejected.rs`
- Modify: `rgui-lang/tests/compile_fail.rs`（核对 glob 覆盖新增样例并更新样例数量说明）
- Modify: `tools/rgui-workspace-checks/src/lib.rs`
- Create: `tools/rgui-workspace-checks/tests/runtime_dependencies.rs`

**Interfaces:**
- Consumes: `syn` AST、`rgui-lang` 的宏重导出、workspace Cargo 元数据。
- Produces: `script! { ... }` 返回普通 Rust 语句块；`rgui-macros` 内部私有校验函数与 `#[cfg(test)]` 单测；运行期依赖审计测试阻止动态引擎、JIT、GC/VM 堆和编译期解析依赖泄漏。

- [x] **Step 1: 写失败的脚本宏和依赖审计测试**

不创建 `rgui-macros/tests/script_rules.rs`，不新增公开的 `validate_script_for_test`。脚本校验器固定为 `rgui-macros/src/script.rs` 中的私有函数，测试放在同文件的私有 `#[cfg(test)] mod tests` 中，用 `quote!` 构造 `proc_macro2::TokenStream` 并调用私有 `parse_script`/`validate_script`；若过程宏 crate 的单测环境无法运行，只保留 `rgui-lang` 的 trybuild 端到端测试，仍不得导出任何测试专用公开 API。单测至少覆盖：

```rust
#[test]
fn accepts_reference_field_parentheses_and_path_calls() {
    let tokens = quote! {
        if (state.button.count < 10) {
            rgui_component_button::update(&mut state.button, event.button);
            state.button.count = (state.button.count + 1);
        } else {
            state.button.count = 0;
        }
    };
    parse_script(tokens).expect("supported script subset");
}

#[test]
fn rejects_while_loops_and_dynamic_identifiers() {
    let loop_error = parse_script(quote! { while state.count < 10 { state.count += 1; } }).unwrap_err();
    assert!(loop_error.to_string().contains("script! 不支持循环语句，行为必须是静态有限代码"));
    let dynamic_error = parse_script(quote! { eval(state.code); }).unwrap_err();
    assert!(dynamic_error.to_string().contains("script! 禁止动态执行标识符 'eval'"));
}
```

`rgui-lang/tests/ui/pass/script_valid.rs` 必须同时覆盖括号、字段访问、路径调用和 `Expr::Reference` 的 `&mut` 参数（包含复合组件实际使用的 `rgui_component_button::update(&mut state.button, event.button);`）：

```rust
struct ButtonState { count: u32 }

#[derive(Clone, Copy)]
enum ButtonEvent { Activate, Reset }

mod rgui_component_button {
    use super::{ButtonEvent, ButtonState};
    pub fn update(state: &mut ButtonState, event: ButtonEvent) {
        match event {
            ButtonEvent::Activate => state.count += 1,
            ButtonEvent::Reset => state.count = 0,
        }
    }
}

struct CounterCardState { button: ButtonState }
struct CounterCardEvent { button: ButtonEvent }

fn main() {
    let mut state = CounterCardState { button: ButtonState { count: 0 } };
    let event = CounterCardEvent { button: ButtonEvent::Activate };
    rgui_lang::script! {
        if (state.button.count < 10) {
            rgui_component_button::update(&mut state.button, event.button);
            state.button.count += 1;
        } else {
            state.button.count = 0;
        }
    }
    let _ = state.button.count;
}
```

四个脚本失败样例及预期诊断：

| 样例 | 内容 | 预期诊断包含 |
|---|---|---|
| `fail/script_undeclared_identifier.rs` | `fn main() { rgui_lang::script! { count += 1; } }` | `cannot find value`（Rust E0425） |
| `fail/script_type_mismatch.rs` | `fn main() { let mut count: u32 = 0; rgui_lang::script! { count = "not a number"; } }` | `mismatched types`（Rust E0308） |
| `fail/script_while_rejected.rs` | `fn main() { let mut count: u32 = 0; rgui_lang::script! { while count < 10 { count += 1; } } }` | `script! 不支持循环语句，行为必须是静态有限代码` |
| `fail/script_eval_rejected.rs` | `fn main() { let eval = 1_u32; rgui_lang::script! { eval; } }` | `script! 禁止动态执行标识符 'eval'` |

`tools/rgui-workspace-checks/tests/runtime_dependencies.rs`：

```rust
use std::collections::BTreeSet;

use cargo_metadata::MetadataCommand;
use rgui_workspace_checks::runtime_closure_without_proc_macro_children;

#[test]
fn runtime_graph_bans_dynamic_engines_jit_gc_and_macro_parser_dependencies() {
    let metadata = MetadataCommand::new().exec().unwrap();
    let runtime_roots = ["rgui-lang"];
    let forbidden = [
        "quick-js", "quickjs", "rquickjs", "boa_engine", "boa_parser", "boa_gc", "rhai",
        "deno_core", "v8", "rusty_v8", "mozjs", "javascriptcore", "mlua", "rlua",
        "wasmtime", "wasmer", "wasmi", "wasm3", "cranelift", "cranelift-codegen", "dynasmrt",
        "gc", "gc-arena", "html5ever", "cssparser", "swc_ecma_parser", "oxc_parser",
        "syn", "quote", "proc-macro2",
    ];
    let graph = runtime_closure_without_proc_macro_children(&metadata, &runtime_roots);
    for name in forbidden {
        assert!(!graph.contains(name), "forbidden runtime dependency: {name}");
    }
    let workspace_members: BTreeSet<_> =
        metadata.workspace_members.iter().cloned().collect();

    let parser_manifests: Vec<_> = metadata
        .packages
        .iter()
        .filter(|package| workspace_members.contains(&package.id))
        .filter(|package| {
            package.dependencies.iter().any(|dep| {
                dep.kind == cargo_metadata::DependencyKind::Normal
                    && matches!(dep.name.as_ref(), "syn" | "quote" | "proc-macro2")
            })
        })
        .map(|package| package.manifest_path.clone())
        .collect();
    assert_eq!(parser_manifests.len(), 1, "rgui-macros/Cargo.toml 必须是唯一声明编译期解析依赖的 manifest");
    assert!(parser_manifests[0].ends_with("rgui-macros/Cargo.toml"));
    let macros = metadata.packages.iter().find(|package| package.name.as_str() == "rgui-macros").unwrap();
    let macro_deps: BTreeSet<_> = macros.dependencies.iter().map(|dep| dep.name.as_str()).collect();
    assert!(macro_deps.contains(&"syn"));
    assert!(macro_deps.contains(&"quote"));
    assert!(macro_deps.contains(&"proc-macro2"));
}
```

测试辅助函数按 workspace resolve 图只遍历 `DependencyKind::Normal` 依赖，忽略 dev-dependencies 与 build-dependencies；遇到 target kind 为 `proc-macro` 的包只记录该包本身（如 `rgui-macros`），不继续遍历它的 `syn`/`quote`/`proc-macro2` 子树，从而区分编译期进程和最终目标运行期依赖闭包。manifest 审计同样只检查 `workspace_members` 中的 package 且只接受 `dep.kind == cargo_metadata::DependencyKind::Normal`，不得把 `None`、Development 或 Build 当作 normal；正式实现前必须依据锁定的 `cargo_metadata 0.19` API 核对字段类型和名称访问方式。另保留 `cargo tree -p rgui-lang -e normal` 输出到验证记录作为人工复核证据。

- [x] **Step 2: 运行测试确认失败**

Run:

```bash
cargo test -p rgui-macros --all-features
cargo test -p rgui-lang --test compile_fail
cargo test -p rgui-workspace-checks --test runtime_dependencies
```
Expected: 均 FAIL；`rgui-lang` 的脚本样例因 `script!` 尚未实现而失败，依赖审计辅助函数尚未实现，私有校验器单测尚未通过。

- [x] **Step 3: 实现受限 `script!` 解析器与类型安全展开**

`rgui-macros/src/script.rs` 固定使用以下私有解析入口：

```rust
use quote::quote;

fn parse_script(tokens: proc_macro2::TokenStream) -> syn::Result<syn::Block> {
    let block = syn::parse2::<syn::Block>(quote!({ #tokens }))?;
    validate_script(&block)?;
    Ok(block)
}

fn validate_script(block: &syn::Block) -> syn::Result<()> {
    // 第一遍先检查所有被禁止的循环与动态执行标识符，确保错误信息优先且具体；
    // 第二遍再按下面的语句/表达式白名单递归校验全部节点。
    // 使用 syn::visit::Visit（syn 已启用 visit feature）或等价手动递归实现。
    let _ = block;
    Ok(())
}
```

过程宏入口调用 `parse_script`，成功时使用 `quote! { #block }` 输出原始 token span 的普通 Rust 语句块，失败时返回 `syn::Error::to_compile_error()`；解析固定使用 `syn::parse2::<syn::Block>(quote!({ #tokens }))`，禁止先格式化字符串再解析，以保证 span 留在原始代码位置。`syn::visit::Visit` 已由 `syn` 的 `visit` feature 提供；实现时必须覆盖白名单与黑名单涉及的全部 AST 节点，且不得导出测试专用公开 API。白名单如下：

- 语句只允许 `Stmt::Local`（`let`）与 `Stmt::Expr`；`let` 初始化表达式递归校验，拒绝 `Stmt::Item`、`Stmt::Macro` 及其它语句。
- 表达式只允许：`Expr::Assign`（`=`）、`Expr::Binary`（算术 `+ - * / %`、比较、逻辑 `&& ||`、复合赋值 `+= -= *= /=`）、一元 `! -`、`if/else`、`Expr::Block`、`Expr::Paren`、路径、字面量、字段访问、索引、函数调用、方法调用、`Expr::Reference`（包括 `&mut`，必须支持 `rgui_component_button::update(&mut state.button, event.button);`）。
- 明确拒绝 `Expr::While`、`Expr::Loop`、`Expr::ForLoop`，在循环关键字 span 返回 `"script! 不支持循环语句，行为必须是静态有限代码"`；拒绝 `match`、闭包、`async`/`await`、`unsafe`、宏调用、`struct/enum/impl/fn` 及其他未列入白名单的 item/表达式，在对应 span 返回包含 `script! 不支持` 的 `syn::Error`。循环检查必须先于通用白名单拒绝执行，确保上述精确诊断不被覆盖。
- 递归检查白名单 AST 中出现的所有标识符与路径段；出现 `eval`、`Function`、`import`、`require` 时在该 ident span 返回 `format!("script! 禁止动态执行标识符 '{name}'")`（例如 `"script! 禁止动态执行标识符 'eval'"`）。该检查必须覆盖每一段路径和每个 ident，而不仅是函数调用名。
- 通过校验后直接返回解析得到的普通 Rust `syn::Block`；宏展开使用 `quote! { #block }` 只生成原始 token span 的普通原生代码，不生成解析器、AST 值、解释器、闭包捕获兜底或外部堆。字段类型、未声明标识符、类型不匹配由 Rust 编译器直接报错，错误 span 必须留在原始代码位置。
- 在 `rgui-lang/src/lib.rs` 完成最终重导出 `pub use rgui_macros::{script, style, view};`，并通过 trybuild 样例验证 `state.button.count += 1`、`if/else`、括号、字段访问、路径调用和 `&mut` 引用参数。

- [x] **Step 4: 实现依赖审计辅助并验证禁令**

在 `tools/rgui-workspace-checks/src/lib.rs` 实现 `pub fn runtime_closure_without_proc_macro_children(metadata: &cargo_metadata::Metadata, roots: &[&str]) -> BTreeSet<String>`，并加入：

1. 解析 workspace resolve 图时只跟随 `dep_kinds` 中的 `DependencyKind::Normal`，不跟随 `Development` 或 `Build`；遇到 `proc-macro` target 的 package 时把该 package 名记入结果后立即停止向下遍历。
2. `rgui-macros/Cargo.toml` 是唯一声明 `syn`/`quote`/`proc-macro2` 的 manifest；禁止名单覆盖动态引擎、JIT、tracing GC/外部 VM 堆、运行期解析器以及泄漏到运行期闭包的编译期解析器。
3. 所有项目 `Cargo.toml` 和 `src/` 源码中不得出现 `unsafe`（由 workspace lint 强制，测试辅助扫描禁止名单只做补充证据）。
4. `runtime_dependencies` 的初始 `runtime_roots` 只能包含 `["rgui-lang"]`；后续 Task 8/9/10/11 每新增一个可运行组件或应用，必须修改 `tools/rgui-workspace-checks/tests/runtime_dependencies.rs` 并追加对应 package 名后重新运行：Task 8 加 `"rgui-component-panel"`、Task 9 加 `"rgui-component-button"`、Task 10 加 `"rgui-component-counter-card"`、Task 11 加 `"rgui-vertical-slice"`。

- [x] **Step 5: 运行脚本与依赖审计测试**

Run:

```bash
cargo test -p rgui-macros --all-features
cargo test -p rgui-lang --all-features
cargo test -p rgui-workspace-checks --test runtime_dependencies --all-features
cargo fmt -p rgui-macros -p rgui-lang -- --check
cargo clippy -p rgui-macros -p rgui-lang --all-targets --all-features -- -D warnings
```

Expected: 所有通过样例与编译失败样例通过（累计 3 个 pass、11 个 compile-fail），私有脚本校验单测通过，运行期依赖审计 PASS，格式与 Clippy 退出码为 `0`。

### Task 8: 基础叶子组件 `rgui-component-panel`

**Files:**
- Modify: `Cargo.toml`（加入 `components/rgui-component-panel` member）
- Create: `components/rgui-component-panel/Cargo.toml`
- Create: `components/rgui-component-panel/src/lib.rs`
- Test: `components/rgui-component-panel/tests/panel.rs`
- Modify: `tools/rgui-workspace-checks/tests/runtime_dependencies.rs`（`runtime_roots` 追加 `rgui-component-panel`）

**Interfaces:**
- Consumes: `rgui_lang::{style, view, StyleSheet, ViewNode}`、`rgui_graphics_core::{DisplayList, RenderTarget}`。
- Produces: `styles() -> StyleSheet`、`view<M>(children: Vec<ViewNode<M>>) -> ViewNode<M>`、`render<M>(children: Vec<ViewNode<M>>, target: RenderTarget) -> DisplayList`。

- [x] **Step 1: 写失败的独立组件测试**

在根 members 加入 `"components/rgui-component-panel"`。创建该 package 的 `Cargo.toml`，使用 workspace 继承字段与 lints，直接依赖只有 `rgui-lang.workspace = true` 与 `rgui-graphics-core.workspace = true`。创建 `tests/panel.rs`：

```rust
use rgui_component_panel::{render, styles, view};
use rgui_graphics_core::{Color, RenderTarget};
use rgui_lang::{view as lang_view, Tag, ViewNode};

#[test]
fn panel_is_an_independent_macro_authored_package() {
    let node: ViewNode<()> = view(vec![lang_view! { <Label label="child" /> }]);
    assert_eq!(node.tag, Tag::Panel);
    assert!(node.classes.iter().any(|class| class == "rgui-panel"));
    assert_eq!(node.children.len(), 1);
    assert_eq!(styles().rules().len(), 1);
}

#[test]
fn panel_renders_background_and_child() {
    let children: Vec<ViewNode<()>> = vec![lang_view! { <Label class="rgui-panel-child" label="A" /> }];
    let list = render(children, RenderTarget::new(240, 140));
    assert!(list.commands.iter().any(|command| matches!(
        command,
        rgui_graphics_core::DrawCommand::FillRect(fill) if fill.color == Color::rgb(17, 24, 39)
    )));
}
```

- [x] **Step 2: 运行测试确认失败**

Run: `cargo test -p rgui-component-panel --test panel`
Expected: FAIL，组件 package 未实现。

- [x] **Step 3: 用宏语言实现 Panel**

`components/rgui-component-panel/src/lib.rs`：

```rust
use rgui_graphics_core::{DisplayList, RenderTarget};
use rgui_lang::{build_display_list, style, view, StyleSheet, ViewNode};

pub fn styles() -> StyleSheet {
    style! { "
        .rgui-panel {
            display: flex;
            flex-direction: column;
            gap: 12px;
            padding: 16px;
            background-color: #111827;
            border-radius: 12px;
        }
    " }
}

pub fn view<M>(children: Vec<ViewNode<M>>) -> ViewNode<M> {
    view! {
        <Panel class="rgui-panel">{children}</Panel>
    }
}

pub fn render<M>(children: Vec<ViewNode<M>>, target: RenderTarget) -> DisplayList {
    let mut list = build_display_list(&view(children), &styles(), target);
    list.set_clear(rgui_graphics_core::Color::TRANSPARENT);
    list
}
```

Panel 不包含脚本逻辑，因此不得导入 `script` 或保留未使用的宏导入；Panel 只依赖 `rgui-lang` 与 `rgui-graphics-core`，不得依赖 `rgui-component-button`、具体 CPU/GPU 后端或应用。

- [x] **Step 4: 验证独立 package 与测试**

先在 `tools/rgui-workspace-checks/tests/runtime_dependencies.rs` 的 `runtime_roots` 中追加 `"rgui-component-panel"`，再运行：

Run:

```bash
cargo check -p rgui-component-panel
cargo test -p rgui-component-panel --all-features
cargo test -p rgui-workspace-checks --test runtime_dependencies --all-features
cargo fmt -p rgui-component-panel -- --check
cargo clippy -p rgui-component-panel --all-targets --all-features -- -D warnings
```

Expected: 独立检查、2 个测试、运行期依赖审计（包含 `rgui-component-panel` 根）、格式和 Clippy 全部退出码 `0`。

### Task 9: 基础叶子组件 `rgui-component-button`

**Files:**
- Modify: `Cargo.toml`（加入 `components/rgui-component-button` member）
- Create: `components/rgui-component-button/Cargo.toml`
- Create: `components/rgui-component-button/src/lib.rs`
- Test: `components/rgui-component-button/tests/button.rs`
- Modify: `tools/rgui-workspace-checks/tests/runtime_dependencies.rs`（`runtime_roots` 追加 `rgui-component-button`）

**Interfaces:**
- Consumes: `rgui_lang::{script, style, view, StyleSheet, ViewNode}`、`rgui_graphics_core::{DisplayList, RenderTarget}`。
- Produces: `ButtonState { count: u32 }`、`ButtonEvent { Activate, Reset }`、`update(&mut ButtonState, ButtonEvent)`、`styles() -> StyleSheet`、`view<M>(label, class, message) -> ViewNode<M>`、`render<M>(...) -> DisplayList`。

- [x] **Step 1: 写失败的按钮行为与渲染测试**

加入 member 并创建仅依赖 `rgui-lang`、`rgui-graphics-core` 的独立 manifest。`tests/button.rs`：

```rust
use rgui_component_button::{styles, update, view, ButtonEvent, ButtonState};
use rgui_graphics_core::RenderTarget;
use rgui_lang::ViewNode;

#[test]
fn script_compiled_update_handles_activate_and_reset() {
    let mut state = ButtonState::default();
    update(&mut state, ButtonEvent::Activate);
    update(&mut state, ButtonEvent::Activate);
    assert_eq!(state.count, 2);
    update(&mut state, ButtonEvent::Reset);
    assert_eq!(state.count, 0);
}

#[test]
fn button_view_carries_class_label_and_message() {
    let node: ViewNode<ButtonEvent> = view("Increment", "rgui-button", ButtonEvent::Activate);
    assert_eq!(node.label.as_deref(), Some("Increment"));
    assert!(node.classes.iter().any(|class| class == "rgui-button"));
    assert_eq!(node.events[0].message, ButtonEvent::Activate);
    assert!(styles().rules().len() >= 2);
}

#[test]
fn render_produces_requested_target() {
    let list = rgui_component_button::render(
        "Increment",
        "rgui-button",
        ButtonEvent::Activate,
        RenderTarget::new(180, 44),
    );
    assert_eq!(list.target, RenderTarget::new(180, 44));
}
```

- [x] **Step 2: 运行测试确认失败**

Run: `cargo test -p rgui-component-button --test button`
Expected: FAIL，组件尚未实现。

- [x] **Step 3: 用 `view!`、`style!`、`script!` 实现 Button**

```rust
use rgui_graphics_core::{Color, DisplayList, RenderTarget};
use rgui_lang::{build_display_list, script, style, view, StyleSheet, ViewNode};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ButtonState { pub count: u32 }

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ButtonEvent { Activate, Reset }

pub fn update(state: &mut ButtonState, event: ButtonEvent) {
    script! {
        if event == ButtonEvent::Activate {
            state.count = state.count + 1;
        } else {
            state.count = 0;
        }
    }
}

pub fn styles() -> StyleSheet {
    style! { "
        .rgui-button {
            display: flex;
            flex-direction: row;
            width: 180px;
            height: 44px;
            padding: 4px;
            background-color: #2563eb;
            border-radius: 8px;
        }
        .rgui-button-active { background-color: #16a34a; }
    " }
}

pub fn view<M>(label: impl Into<String>, class: impl Into<String>, message: M) -> ViewNode<M> {
    let label = label.into();
    let class = class.into();
    view! {
        <Button class={class} label={label} on-click={message} />
    }
}

pub fn render<M>(label: impl Into<String>, class: impl Into<String>, message: M, target: RenderTarget) -> DisplayList {
    let mut list = build_display_list(&view(label, class, message), &styles(), target);
    list.set_clear(Color::TRANSPARENT);
    list
}
```

- [x] **Step 4: 运行 Button 独立测试、格式与 Clippy**

先在 `tools/rgui-workspace-checks/tests/runtime_dependencies.rs` 的 `runtime_roots` 中追加 `"rgui-component-button"`，再运行：

Run:

```bash
cargo check -p rgui-component-button
cargo test -p rgui-component-button --all-features
cargo test -p rgui-workspace-checks --test runtime_dependencies --all-features
cargo fmt -p rgui-component-button -- --check
cargo clippy -p rgui-component-button --all-targets --all-features -- -D warnings
```

Expected: 独立检查、3 个测试、运行期依赖审计（包含 `rgui-component-button` 根）、格式和 Clippy 全部退出码 `0`。

### Task 10: 复合组件 `rgui-component-counter-card` 与无环向下 DAG 审计

**Files:**
- Modify: `Cargo.toml`（加入 `components/rgui-component-counter-card` member）
- Create: `components/rgui-component-counter-card/Cargo.toml`
- Create: `components/rgui-component-counter-card/src/lib.rs`
- Test: `components/rgui-component-counter-card/tests/counter_card.rs`
- Modify: `tools/rgui-workspace-checks/src/lib.rs`
- Create: `tools/rgui-workspace-checks/tests/dependency_policy.rs`
- Modify: `tools/rgui-workspace-checks/tests/runtime_dependencies.rs`（`runtime_roots` 追加 `rgui-component-counter-card`）

**Interfaces:**
- Consumes: `rgui_component_panel::{styles, view}`、`rgui_component_button::{update, view, ButtonEvent, ButtonState}`、`rgui_lang`、`rgui_graphics_core`。
- Produces: `CounterCardState`、`CounterCardEvent`、`update(&mut CounterCardState, CounterCardEvent)`、`styles() -> StyleSheet`、`view(&CounterCardState) -> ViewNode<CounterCardEvent>`、`display_list(&CounterCardState, RenderTarget) -> DisplayList`；组件 package 依赖策略测试。

- [x] **Step 1: 写失败的复合组件行为测试**

在根 members 加入复合组件。创建独立 manifest，直接依赖列为 `rgui-component-panel`、`rgui-component-button`、`rgui-lang`、`rgui-graphics-core`。`tests/counter_card.rs`：

```rust
use rgui_component_button::ButtonEvent;
use rgui_component_counter_card::{display_list, update, CounterCardEvent, CounterCardState};
use rgui_graphics_core::{Color, DrawCommand, Rect, RenderTarget};

#[test]
fn initial_display_list_places_label_and_blue_button() {
    let state = CounterCardState::default();
    let list = display_list(&state, RenderTarget::new(320, 200));
    assert_eq!(list.target, RenderTarget::new(320, 200));
    assert!(list.commands.iter().any(|command| matches!(
        command,
        DrawCommand::FillRect(fill)
            if fill.rect == Rect::new(32.0, 68.0, 180.0, 44.0)
                && fill.color == Color::rgb(37, 99, 235)
    )));
}

#[test]
fn script_update_changes_visible_button_color_after_activate() {
    let mut state = CounterCardState::default();
    update(&mut state, CounterCardEvent { button: ButtonEvent::Activate });
    assert_eq!(state.button.count, 1);
    let list = display_list(&state, RenderTarget::new(320, 200));
    assert!(list.commands.iter().any(|command| matches!(
        command,
        DrawCommand::FillRect(fill)
            if fill.rect == Rect::new(32.0, 68.0, 180.0, 44.0)
                && fill.color == Color::rgb(22, 163, 74)
    )));
}
```

- [x] **Step 2: 运行测试确认失败**

Run: `cargo test -p rgui-component-counter-card --test counter_card`
Expected: FAIL，复合组件尚未实现。

- [x] **Step 3: 实现复合组件并保持向下依赖**

`components/rgui-component-counter-card/src/lib.rs`：

```rust
use rgui_component_button::{ButtonEvent, ButtonState};
use rgui_graphics_core::{Color, DisplayList, RenderTarget};
use rgui_lang::{build_display_list, script, style, view, StyleSheet, ViewNode};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct CounterCardState { pub button: ButtonState }

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CounterCardEvent { pub button: ButtonEvent }

pub fn update(state: &mut CounterCardState, event: CounterCardEvent) {
    script! {
        rgui_component_button::update(&mut state.button, event.button);
    }
}

fn card_styles() -> StyleSheet {
    style! { "
        .rgui-counter-card {
            display: flex;
            flex-direction: column;
            width: 320px;
            height: 200px;
            padding: 16px;
            background-color: #0f172a;
        }
        .rgui-panel {
            width: 288px;
            height: 168px;
        }
        .rgui-counter-value {
            width: 256px;
            height: 24px;
            background-color: #e5e7eb;
            border-radius: 4px;
        }
    " }
}

pub fn styles() -> StyleSheet {
    StyleSheet::merge([
        rgui_component_panel::styles(),
        rgui_component_button::styles(),
        card_styles(),
    ])
}

pub fn view(state: &CounterCardState) -> ViewNode<CounterCardEvent> {
    let value_label = format!("Count: {}", state.button.count);
    let button_class = if state.button.count == 0 {
        "rgui-button"
    } else {
        "rgui-button rgui-button-active"
    };
    let button = rgui_component_button::view(
        value_label.clone(),
        button_class,
        CounterCardEvent { button: ButtonEvent::Activate },
    );
    let value = view! { <Label class="rgui-counter-value" label={value_label} /> };
    let panel = rgui_component_panel::view(vec![value, button]);
    view! { <Column class="rgui-counter-card">{panel}</Column> }
}

pub fn display_list(state: &CounterCardState, target: RenderTarget) -> DisplayList {
    let mut list = build_display_list(&view(state), &styles(), target);
    list.set_clear(Color::rgb(15, 23, 42));
    list
}
```

复合组件样式合并顺序固定为 Panel → Button → Card，不得更改。`card_styles()` 中的 `.rgui-panel` 只允许显式覆盖必要的 `width` 与 `height`，不得覆盖 Panel 的 `padding`、`gap` 或 `background-color`；`StyleSheet::resolve` 按字段级非 `None` 覆盖，未覆盖字段必须继承 Panel 的定义。

- [x] **Step 4: 实现组件 package 与 DAG 策略测试**

`tools/rgui-workspace-checks/tests/dependency_policy.rs` 使用 `cargo_metadata`：

1. 收集 manifest 路径位于 `components/` 下且属于 workspace 的 package，断言恰好含 `rgui-component-panel`、`rgui-component-button`、`rgui-component-counter-card`，且每个 package 拥有 `src/lib.rs` 的 lib target。
2. 只读取 `dependency.kind == cargo_metadata::DependencyKind::Normal` 的项目依赖，不得把 `None`、Development 或 Build 当作 normal；断言三个组件都不依赖 `rgui-graphics-cpu`、`rgui-graphics-gpu` 或任何位于 `apps/` 下的 package。正式实现前按锁定的 `cargo_metadata 0.19` API 核对字段类型与名称访问方式。
3. 断言基础组件 `rgui-component-panel` 与 `rgui-component-button` 的 GUI 项目 normal 依赖集合只包含 `rgui-lang` 与 `rgui-graphics-core`，不含其他组件。
4. 断言 `rgui-component-counter-card` 的 normal 依赖包含两个基础组件、`rgui-lang`、`rgui-graphics-core`，并断言其依赖的组件均为更低层 DAG 节点。
5. 通过 DFS 检测组件子图无环；计算拓扑层级：基础组件层级 `0`，复合组件层级为 `1 + max(依赖组件层级)`，断言每条组件依赖边目标层级小于源层级。
6. 对每个组件解析 normal 依赖闭包，断言包含 `rgui-graphics-core`，不包含 CPU/GPU 或 app；并断言组件源码读取结果中至少出现 `view!`，Button 至少出现 `script!`。
7. 失败诊断必须包含违规 package 名与依赖边，例如 `component rgui-component-panel illegally depends on rgui-graphics-cpu`。

- [x] **Step 5: 运行复合组件、DAG 审计与独立编译**

先在 `tools/rgui-workspace-checks/tests/runtime_dependencies.rs` 的 `runtime_roots` 中追加 `"rgui-component-counter-card"`，再运行：

Run:

```bash
cargo test -p rgui-component-counter-card --all-features
cargo test -p rgui-workspace-checks --test dependency_policy --all-features
cargo test -p rgui-workspace-checks --test runtime_dependencies --all-features
cargo check -p rgui-component-panel
cargo check -p rgui-component-button
cargo check -p rgui-component-counter-card
cargo fmt -p rgui-component-counter-card -p rgui-workspace-checks -- --check
cargo clippy -p rgui-component-counter-card --all-targets --all-features -- -D warnings
```

Expected: 复合组件行为测试 2 个 PASS，DAG/package 审计 PASS，运行期依赖审计（包含 `rgui-component-counter-card` 根）PASS，三个组件独立 `cargo check` 全部退出码 `0`。

### Task 11: 垂直切片应用、双后端离屏渲染与 CLI 产物

**Files:**
- Modify: `Cargo.toml`（加入 `apps/rgui-vertical-slice` member）
- Create: `apps/rgui-vertical-slice/Cargo.toml`
- Create: `apps/rgui-vertical-slice/src/lib.rs`
- Create: `apps/rgui-vertical-slice/src/artifacts.rs`
- Create: `apps/rgui-vertical-slice/src/main.rs`
- Test: `apps/rgui-vertical-slice/tests/vertical_slice.rs`
- Modify: `tools/rgui-workspace-checks/tests/runtime_dependencies.rs`

**Interfaces:**
- Consumes: 复合组件、`rgui-graphics-cpu`、`rgui-graphics-gpu`、`rgui-graphics-core`、`png`。
- Produces: `VerticalSlice`、`display_list()`、`dispatch(CounterCardEvent)`、CPU/GPU 渲染对比测试、PNG 输出文件和按 `--backend` 契约返回确定退出码的 CLI（`cpu`/`both` 成功为 `0`，`gpu` 不可用为非零，非法参数为 `2`）。

- [x] **Step 1: 写失败的端到端测试**

加入 app member，manifest 依赖 `rgui-component-counter-card`、`rgui-lang`、`rgui-graphics-core`、`rgui-graphics-cpu`、`rgui-graphics-gpu`、`png`；另在 `[dev-dependencies]` 增加 `rgui-component-button.workspace = true`，供集成测试直接构造 `ButtonEvent`。`tests/vertical_slice.rs`：

```rust
use rgui_component_button::ButtonEvent;
use rgui_component_counter_card::CounterCardEvent;
use rgui_graphics_core::{Color, RenderBackend, RenderError};
use rgui_graphics_cpu::CpuRenderer;
use rgui_graphics_gpu::GpuRenderer;
use rgui_vertical_slice::VerticalSlice;

#[test]
fn click_updates_state_display_list_and_cpu_frame() {
    let mut slice = VerticalSlice::default();
    let before = CpuRenderer::new().render(&slice.display_list()).unwrap();
    assert_eq!(before.pixel(40, 80), Some([37, 99, 235, 255]));
    slice.dispatch(CounterCardEvent { button: ButtonEvent::Activate });
    assert_eq!(slice.state.button.count, 1);
    let after = CpuRenderer::new().render(&slice.display_list()).unwrap();
    assert_eq!(after.target, before.target);
    assert_eq!(after.pixel(40, 80), Some([22, 163, 74, 255]));
    assert_eq!(after.pixel(2, 2), Some([15, 23, 42, 255]));
    assert!(after.rgba8.iter().any(|channel| *channel != 0));
    assert_eq!(Color::rgb(15, 23, 42).a, 255);
}

#[test]
fn cpu_and_gpu_render_same_slice_within_declared_tolerance() {
    let mut slice = VerticalSlice::default();
    slice.dispatch(CounterCardEvent { button: ButtonEvent::Activate });
    let list = slice.display_list();
    let cpu = CpuRenderer::new().render(&list).unwrap();
    let mut gpu = match GpuRenderer::new() {
        Ok(renderer) => renderer,
        Err(RenderError::GpuUnavailable(reason)) => {
            eprintln!("SKIP GPU vertical slice: explicit GpuUnavailable: {reason}");
            return;
        }
        Err(other) => panic!("unexpected GPU error: {other}"),
    };
    let gpu_frame = gpu.render(&list).unwrap();
    assert_eq!(cpu.target, gpu_frame.target);
    assert_eq!(cpu.pixel(40, 80), gpu_frame.pixel(40, 80));
    let max_diff = cpu.rgba8.iter().zip(&gpu_frame.rgba8)
        .map(|(left, right)| left.abs_diff(*right))
        .max()
        .unwrap_or(0);
    assert!(max_diff <= 3, "vertical slice max channel diff: {max_diff}");
}
```

- [x] **Step 2: 运行测试确认失败**

Run: `cargo test -p rgui-vertical-slice --test vertical_slice`
Expected: FAIL，app 尚未实现。

- [x] **Step 3: 实现应用状态、PNG 写出与 CLI**

`src/lib.rs`：

```rust
use rgui_component_counter_card::{
    display_list as counter_card_display_list,
    update,
    CounterCardEvent,
    CounterCardState,
};
use rgui_graphics_core::{DisplayList, RenderTarget};

pub mod artifacts;

pub const VIEWPORT: RenderTarget = RenderTarget::new(320, 200);

#[derive(Debug, Clone, Copy, Default)]
pub struct VerticalSlice { pub state: CounterCardState }

impl VerticalSlice {
    #[must_use]
    pub fn display_list(&self) -> DisplayList {
        counter_card_display_list(&self.state, VIEWPORT)
    }
    pub fn dispatch(&mut self, event: CounterCardEvent) { update(&mut self.state, event); }
}
```

`src/artifacts.rs` 实现 `write_png(path: &Path, frame: &Frame) -> Result<(), Box<dyn Error>>`：创建父目录，将预乘 RGBA8 转换为直通 alpha 后使用 `png::Encoder` 写出 8-bit RGBA PNG。逐像素转换规则固定为：`a == 0` 时 RGB 输出 `0`；否则每个预乘通道 `c` 计算 `(c as f64 * 255.0 / a as f64).round() as i32`，再截断到 `0..=255`，alpha 保持原值。

`src/main.rs` 解析 `--backend cpu|gpu|both`（缺省 `both`）：

- `cpu`：创建 `CpuRenderer`，渲染 `slice.display_list()`，写 `artifacts/renders/vertical-slice-cpu.png`，退出码 `0`。
- `gpu`：显式创建 `GpuRenderer`，若返回 `GpuUnavailable` 则返回错误并让进程非零退出；成功时写 `artifacts/renders/vertical-slice-gpu.png`。
- `both`：始终写 CPU 产物；尝试 GPU 并写 GPU 产物；若 GPU 返回 `GpuUnavailable(reason)`，向 stdout 打印 `GPU unavailable: <reason>`，不 panic、不静默回退、仍以 `0` 退出；其他错误必须以非零退出。
- 不支持参数时向 stderr 打印 `usage: rgui-vertical-slice [--backend cpu|gpu|both]` 并退出码 `2`。

CPU 与 GPU 产物必须独立写出，不得用 CPU 结果伪装 GPU 产物；任何返回的渲染错误都必须显式传播，不能吞掉。

- [x] **Step 4: 把应用加入运行期依赖审计并运行端到端测试**

在 `tools/rgui-workspace-checks/tests/runtime_dependencies.rs` 的 `runtime_roots` 追加 `"rgui-vertical-slice"`，确保 app 运行期闭包无禁止依赖、无 `syn/quote/proc-macro2`（过程宏子树已剪枝）。

Run:

```bash
cargo test -p rgui-vertical-slice --all-features
cargo test -p rgui-workspace-checks --all-features
cargo run -p rgui-vertical-slice -- --backend cpu
cargo run -p rgui-vertical-slice -- --backend both
test -s artifacts/renders/vertical-slice-cpu.png
```

Expected: 垂直切片 2 个测试通过（GPU 可用时真实渲染比较，无适配器时打印显式跳过原因）；CLI 两次退出码 `0`，CPU PNG 存在且非空；`both` 在有可用 GPU 时同时生成 `vertical-slice-gpu.png`。

- [x] **Step 5: 运行应用与检查包格式**

Run:

```bash
cargo fmt -p rgui-vertical-slice -p rgui-workspace-checks -- --check
cargo clippy -p rgui-vertical-slice -p rgui-workspace-checks --all-targets --all-features -- -D warnings
```

Expected: 格式与 Clippy 退出码 `0`。

### Task 12: 文档、ECC 审查、全量质量门禁与 Git 可提交性

**Files:**
- Modify: `README.md`
- Create: `docs/architecture.md`
- Create: `docs/language-subset.md`
- Create: `docs/component-guide.md`
- Create: `docs/verification.md`
- Create: `docs/reviews/ecc-rust-security-review.md`
- Create: `docs/reviews/consistency-audit.md`
- Modify: `openspec/changes/rebuild-layered-rgui/tasks.md`
- Modify: `docs/superpowers/plans/2026-12-28-rebuild-layered-rgui.md`

**Interfaces:**
- Consumes: 全部实现、测试、命令行产物与 CI 式质量检查。
- Produces: 可复现的中文文档、ECC Rust/安全审查报告、一致性审计报告、展开全部验证证据的最终门禁状态；不创建提交、不推送。

- [x] **Step 1: 编写完整架构、语言子集、组件指南与验证文档**

`README.md` 至少包含：

- 三层依赖图：`rgui-graphics-core` ← `rgui-graphics-cpu`/`rgui-graphics-gpu`；`rgui-lang` → `rgui-graphics-core`；组件 → `rgui-lang` + `rgui-graphics-core`；复合组件 → 低层组件；app → 复合组件 + CPU/GPU + core。
- 常用命令：`cargo fmt --all -- --check`、`cargo clippy --workspace --all-targets --all-features -- -D warnings`、`cargo test --workspace --all-features`、`cargo run -p rgui-vertical-slice -- --backend both`。
- 首轮为离屏架构垂直切片，未包含窗口、事件循环、文本整形、字体排版与完整网页标准兼容。

`docs/architecture.md` 明确三个绘制 crate 的职责、共享契约、为什么组件不链接 CPU/GPU、GPU 不可用错误语义、预乘 RGBA8 输出约定。

`docs/language-subset.md` 逐项列出三类宏的关键字/属性/选择器/语句白名单、静态错误规则与禁用动态引擎/JIT/tracing GC/外部 VM 堆硬约束，明确未支持语法在编译期报错。

`docs/component-guide.md` 给出新增基础组件与复合组件的目录模板、manifest 依赖清单、DAG 规则、独立检查命令和“不得依赖应用/后端”的审计要求。

`docs/verification.md` 必须记录真实执行日期、每条命令的退出码与关键输出、GPU 是否可用、CPU/GPU 最大像素差、产物路径和对应提交/工作区状态。至少包含以下实际结果：`cargo fmt --all -- --check`、`cargo clippy --workspace --all-targets --all-features -- -D warnings`、`cargo test --workspace --all-features`，`rgui-component-panel`、`rgui-component-button`、`rgui-component-counter-card` 三个独立 `cargo check`，`rgui-vertical-slice` 的 `--backend cpu`、`--backend gpu`、`--backend both` 三次 CLI 运行结果，以及 `git remote get-url origin`、`git config --get branch.main.remote`、`git config --get branch.main.merge`、`git status --short`、`git diff --check`、`git fsck --full`、`git var GIT_AUTHOR_IDENT` 的实际结果。无适配器时 `--backend gpu` 预期非零并包含 `GpuUnavailable`，`--backend both` 预期退出码 `0` 且 stdout 输出 `GPU unavailable: <reason>`；必须如实记录，不得填写未执行的命令或伪造退出码。

- [x] **Step 2: 加载 ECC 专项能力并执行 Rust/安全审查**

读取并应用 ECC `rust-patterns`、`rust-testing`、`security-review` 的规则；按 T3 审查要求检查：所有权与借用、错误传播、`#[must_use]`、无 `unsafe`、无 panic 的 GPU 不可用路径、编译期宏诊断、组件边界与 DAG、运行期依赖禁用、PNG 路径/输入处理和 CLI 退出码。

将审查结论写入 `docs/reviews/ecc-rust-security-review.md`，必须包含审查范围、发现项、修复提交/文件、复验命令、开放项数量（最终必须为 `0`）、`unsafe` 数量（最终必须为 `0`）、运行期动态引擎/GC 检查结果。发现项修复后重新运行受影响测试和全量门禁，不得只改报告。

- [x] **Step 3: 执行完整静态分析、测试和组件隔离检查**

Run:

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo test --workspace --all-features
cargo check -p rgui-component-panel
cargo check -p rgui-component-button
cargo check -p rgui-component-counter-card
cargo run -p rgui-vertical-slice -- --backend cpu
cargo run -p rgui-vertical-slice -- --backend both
cargo run -p rgui-vertical-slice -- --backend gpu; printf 'gpu_exit=%s\n' "$?"
```

Expected: 格式、Clippy、全量测试和三个独立组件检查退出码均为 `0`；`cargo test` 包含单元测试、trybuild 编译失败测试、CPU/GPU 一致性测试、组件 DAG 与依赖审计测试；GPU 可用时真实比较通过，无适配器时输出明确 `GpuUnavailable` 跳过原因。`--backend cpu` 与 `--backend both` 预期退出码 `0` 并生成 CPU PNG；`both` 在 GPU 可用时生成 GPU PNG，否则 stdout 输出 `GPU unavailable: <reason>`。`--backend gpu` 在有适配器时退出码 `0` 并生成 GPU PNG，无适配器时必须非零且包含 `GpuUnavailable`，不得回退生成 CPU 产物；将三次实际结果完整记录到 `docs/verification.md`。

- [x] **Step 4: 运行运行期依赖与源码禁令复核**

Run:

```bash
cargo tree -p rgui-lang -e normal
cargo tree -p rgui-component-panel -e normal
cargo tree -p rgui-component-button -e normal
cargo tree -p rgui-component-counter-card -e normal
cargo tree -p rgui-vertical-slice -e normal
```

Expected: 运行期依赖树没有 QuickJS/Boa/Rhai/V8/Deno/Lua/Wasmtime/Wasmer、tracing GC、外部 VM 堆或运行期解析器。`cargo tree` 只作为人工复核证据，不能单独证明过程宏 crate 永远不会出现在展示树中；权威检查是：`rgui-macros/Cargo.toml` 是唯一声明 `syn`/`quote`/`proc-macro2` 的 workspace manifest，且 `runtime_dependencies` 测试按目标 kind 剪枝过程宏子树后验证它们不在目标运行期闭包中。将 `cargo tree` 输出与 `runtime_dependencies` 测试结果一并记录。

- [x] **Step 5: 运行 OpenSpec、Git 完整性和提交能力检查**

Run:

```bash
openspec validate rebuild-layered-rgui --type change --strict --json --no-interactive
git remote get-url origin
git config --get branch.main.remote
git config --get branch.main.merge
git diff --check
git fsck --full
git var GIT_AUTHOR_IDENT
git rev-parse HEAD
git status --short
```

Expected: OpenSpec `1/1 valid`；远程地址为 `https://github.com/ceco3000/rust-gui.git`；上游分别为 `origin` 与 `refs/heads/main`；`git diff --check`、`git fsck --full`、`git var GIT_AUTHOR_IDENT` 退出码 `0`；`git rev-parse HEAD` 与 `/tmp/rgui-head-before.txt` 相同；`git status` 显示旧文件删除与新文件新增，未创建新提交或推送。以上实际结果必须写入 `docs/verification.md`。

- [x] **Step 6: 更新任务、计划状态并写一致性审计报告**

仅在第 1–5 步全部通过后：

1. 将 `openspec/changes/rebuild-layered-rgui/tasks.md` 中已实际完成的条目改为 `[x]`，未完成条目保持 `[ ]`。
2. 将本计划实际完成步骤改为 `[x]`，把顶部状态更新为 `> 执行状态：已完成（验证证据见 docs/verification.md）`。
3. 在 `docs/reviews/consistency-audit.md` 建立表格，将每个 OpenSpec capability/scenario 对应到实现文件、测试/命令、实际结果与报告位置；确认无未勾选任务、无占位符、无过期口径、ECC 开放项为 `0`、所有声明和证据一致。
4. 运行最终一致性复核：

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo test --workspace --all-features
git status --short
```

Expected: 全部通过；没有生成提交；工作区保持可检查、可暂存、可提交状态。随后停止并请求最终 `delivery_approved` 审批，不得自行提交或推送。
