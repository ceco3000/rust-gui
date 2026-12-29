# 无窗口交互运行时基础实现计划

> **执行状态：已完成并归档。**

> **For agentic workers:** 必须使用 `superpowers:subagent-driven-development`（推荐）或 `superpowers:executing-plans` 按任务逐步实施。步骤使用复选框（`- [ ]`）跟踪。每个任务先写失败测试，再写最小实现并复跑验证；本仓库禁止在未获用户明确要求时执行 `git commit`、创建分支或推送。

**Goal / 目标：** 在已完成的 `LayoutTree` 与 `LayoutTree::hit_test` 之上增加独立的无窗口交互运行时 `rgui-runtime`，实现规范输入事件、同节点按下/释放点击判定、目标到根的确定冒泡、可见 `Button` 焦点遍历与重新布局复核、`Enter`/`Space` 键盘激活、类型化消息输出及确定性重放，并通过 `VerticalSliceSession` 证明真实布局输入可以驱动 `CounterCard` 状态与显示列表更新。

**Architecture / 架构：** 新增只依赖 `rgui-lang` 与 `rgui-graphics-core` 的 `rgui-runtime` crate。`InteractionRuntime<M>` 显式持有当前 `ViewNode<M>`、由其统一计算的 `LayoutTree`、布局修订号、指针按下次态与焦点快照；`dispatch` 只消费规范输入并通过 `LayoutTree::hit_test` 路由，不访问后端、不持有全局可变状态。应用层拥有组件状态和 reducer，`rgui-vertical-slice` 新增会话按顺序消费运行时返回的消息，状态变化后重建视图并调用 `sync`。本轮不增加平台窗口、事件循环、异步调度、样式解析、pointer capture 或无障碍语义树。

**Tech Stack / 技术栈：** Rust 2021、MSRV 1.85、Cargo workspace、现有 `rgui-lang` / `rgui-graphics-core`、组件与 CPU/GPU 离屏渲染验证；无新增第三方依赖、无 `unsafe`、无运行期动态解释器、JIT 或 tracing GC。

**Spec / 规格：**

- `openspec/changes/headless-interaction-runtime-foundation/proposal.md`
- `openspec/changes/headless-interaction-runtime-foundation/design.md`
- `openspec/changes/headless-interaction-runtime-foundation/specs/headless-interaction-runtime/spec.md`
- `openspec/changes/headless-interaction-runtime-foundation/tasks.md`
- `docs/framework-blueprint.md` 第 6.1、6.8 节

## Global Constraints

- 仅实施已批准的 `headless-interaction-runtime` 范围，不实现原生窗口、系统事件循环、IME、剪贴板、拖放、系统对话框、pointer capture、hover/enter/leave、disabled、右键、双击、多点触控、快捷键系统、异步任务、取消、定时器、动画、失效传播、帧调度、无障碍语义树或运行期 HTML/CSS/JS 解析器。
- 不修改既有布局算法、文本测量、滚动、嵌套裁剪、z-index、增量布局、宏语法、组件职责或 CPU/GPU 渲染契约。
- `rgui-runtime` 的正常直接依赖必须恰好为 `rgui-lang` 与 `rgui-graphics-core`；组件不得直接或间接依赖 `rgui-runtime`、CPU/GPU 后端或应用；workspace 内部依赖保持向下无环。
- 保持 `unsafe_code = "deny"`；不得引入运行期 HTML/CSS/JS 解析器、脚本引擎、JIT、tracing GC 或外部 VM。
- 修改 Rust 源码前必须加载 ECC 的 `rust-patterns` 与 `rust-testing`；实现完成后加载并使用 `security-review` 与 Rust 专项审查，所有发现关闭后记录中文审查报告。
- 所有新增公开构造方法和无副作用查询方法必须带 `#[must_use]`。
- 所有文档、计划、审查和验证记录使用简体中文；API 名称、命令、路径与错误原文保持原样。
- 不得手工编辑 `.codex/delivery-state.json`，不得自行记录或模拟用户批准；证据只通过 Delivery Conductor 脚本记录。
- 计划获批前只允许写入 `openspec/`、`docs/plans/`、`docs/superpowers/plans/`、`artifacts/design/` 下的文件；不得修改 `Cargo.toml`、`src/`、`tests/` 或 `.codex/`。
- 不得自行 `git commit`、创建分支、推送、发布或提前归档 OpenSpec；delivery approval 通过后再归档，提交和推送仅在用户明确要求时执行。

## File Structure

| 路径 | 责任 |
|---|---|
| `Cargo.toml` | 注册 `rgui-runtime` workspace 成员与 workspace 依赖 |
| `rgui-runtime/Cargo.toml` | 新 crate 清单，仅依赖 `rgui-lang` 与 `rgui-graphics-core` |
| `rgui-runtime/src/lib.rs` | 导出规范输入类型与 `InteractionRuntime` |
| `rgui-runtime/src/input.rs` | 定义 `InputEvent`、`Key`、`Modifiers` |
| `rgui-runtime/src/runtime.rs` | 实现同步、修订号、命中点击状态机、冒泡、焦点遍历、复核与键盘激活 |
| `rgui-runtime/tests/support/mod.rs` | 测试视图、样式、几何坐标与输入事件辅助 |
| `rgui-runtime/tests/input_events.rs` | 输入类型可比较、复制、Shift 修饰与逻辑坐标边界测试 |
| `rgui-runtime/tests/pointer_routing.rs` | 点击状态机、非有限输入、冒泡顺序、多绑定、不可见/透明/零尺寸/视口外与跨同步测试 |
| `rgui-runtime/tests/focus_keyboard.rs` | 焦点遍历、点击转移、重新布局保留/清除、Enter/Space 激活与 KeyUp 测试 |
| `rgui-runtime/tests/replay.rs` | 独立实例确定性重放与失败路径稳定性测试 |
| `apps/rgui-vertical-slice/Cargo.toml` | 增加 `rgui-runtime.workspace = true` |
| `apps/rgui-vertical-slice/src/lib.rs` | 新增 `VerticalSliceSession`，保持既有 `VerticalSlice` 不变 |
| `apps/rgui-vertical-slice/tests/interaction_session.rs` | 真实按钮几何、显示列表颜色、键盘交互与状态同步集成测试 |
| `tools/rgui-workspace-checks/tests/runtime_dependencies.rs` | 把 `rgui-runtime` 纳入运行期依赖根并验证其依赖边界 |
| `tools/rgui-workspace-checks/tests/dependency_policy.rs` | 断言组件不依赖运行时、运行时仅依赖语言与图形核心、workspace 内部图无环 |
| `docs/interaction-runtime.md` | 新增交互运行时公开契约、状态机、焦点、重放与限制文档 |
| `docs/architecture.md` | 回写 `rgui-runtime` 的层级、所有权与数据流 |
| `docs/framework-blueprint.md` | 仅根据实际验证结果更新第 6.1、6.8 节成熟度、差距与版本记录 |
| `docs/verification.md` | 追加本轮实际验证命令、退出码、测试结果与限制 |
| `docs/superpowers/reviews/2026-12-29-headless-interaction-runtime-review.md` | ECC Rust 与安全审查记录 |
| `docs/superpowers/reviews/2026-12-29-headless-interaction-runtime-consistency.md` | 交付前与归档后一致性审计记录 |
| `openspec/changes/headless-interaction-runtime-foundation/tasks.md` | 仅在对应验证通过后勾选完成项 |

## Public Interfaces

本计划实施后必须保持以下公开契约：

```rust
// rgui-runtime/src/input.rs
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Key {
    Tab,
    Enter,
    Space,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Modifiers {
    pub shift: bool,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum InputEvent {
    PointerMove { position: Point },
    PointerPress { position: Point },
    PointerRelease { position: Point },
    KeyDown { key: Key, modifiers: Modifiers },
    KeyUp { key: Key, modifiers: Modifiers },
}
```

```rust
// rgui-runtime/src/runtime.rs
pub struct InteractionRuntime<M> {
    view: ViewNode<M>,
    layout: LayoutTree,
    revision: u64,
    pressed: Option<PressedNode>,
    focus: Option<FocusSnapshot>,
}

impl<M> InteractionRuntime<M> {
    #[must_use]
    pub fn new(view: ViewNode<M>, sheet: &StyleSheet, target: RenderTarget) -> Self;

    pub fn sync(&mut self, view: ViewNode<M>, sheet: &StyleSheet, target: RenderTarget);

    #[must_use]
    pub fn layout(&self) -> &LayoutTree;

    #[must_use]
    pub fn focused_node(&self) -> Option<LayoutNodeId>;
}

impl<M: Clone> InteractionRuntime<M> {
    pub fn dispatch(&mut self, event: InputEvent) -> Vec<M>;
}
```

```rust
// apps/rgui-vertical-slice/src/lib.rs
pub struct VerticalSliceSession {
    state: CounterCardState,
    runtime: InteractionRuntime<CounterCardEvent>,
}

impl Default for VerticalSliceSession {
    fn default() -> Self {
        Self::new()
    }
}

impl VerticalSliceSession {
    #[must_use]
    pub fn new() -> Self;

    #[must_use]
    pub fn state(&self) -> CounterCardState;

    #[must_use]
    pub fn display_list(&self) -> DisplayList;

    #[must_use]
    pub fn layout(&self) -> &LayoutTree;

    #[must_use]
    pub fn focused_node(&self) -> Option<LayoutNodeId>;

    pub fn handle_input(&mut self, event: InputEvent) -> Vec<CounterCardEvent>;
}
```

## Test Strategy

| 验收域 | 自动化证据 |
|---|---|
| 输入模型与非有限值 | `input_events.rs`、`pointer_routing.rs` |
| 同节点点击、冒泡顺序、多绑定、跨 sync | `pointer_routing.rs` |
| 可见按钮先序焦点、回绕、点击转移、sync 复核 | `focus_keyboard.rs` |
| Enter/Space 激活、KeyUp 不重复、Shift 仅影响 Tab | `focus_keyboard.rs` |
| 独立实例确定性重放与失败路径稳定性 | `replay.rs` |
| 真实几何驱动 CounterCard 与显示列表 | `interaction_session.rs`、既有 `vertical_slice.rs` |
| 依赖方向、无环 DAG、禁用运行期依赖 | `runtime_dependencies.rs`、`dependency_policy.rs` |
| 格式、Clippy、全量测试、CPU/GPU 垂直切片、OpenSpec 校验 | Task 7 全量门禁 |

## Task 1：建立 `rgui-runtime` crate 与规范输入模型

**Files:**

- Modify: `Cargo.toml`
- Create: `rgui-runtime/Cargo.toml`
- Create: `rgui-runtime/src/lib.rs`
- Create: `rgui-runtime/src/input.rs`
- Create: `rgui-runtime/tests/input_events.rs`

### Step 1：先写失败的输入模型测试

创建 `rgui-runtime/tests/input_events.rs`：

```rust
use rgui_graphics_core::Point;
use rgui_runtime::{InputEvent, Key, Modifiers};

#[test]
fn input_events_are_debug_copy_and_partial_eq() {
    let event = InputEvent::KeyDown {
        key: Key::Tab,
        modifiers: Modifiers { shift: true },
    };
    let copied = event;

    assert_eq!(event, copied);
    assert_eq!(format!("{event:?}"), format!("{copied:?}"));
    assert_ne!(
        event,
        InputEvent::KeyDown {
            key: Key::Tab,
            modifiers: Modifiers { shift: false },
        }
    );
}

#[test]
fn input_events_cover_pointer_and_required_keys() {
    let position = Point::new(12.5, 24.0);
    assert_eq!(
        InputEvent::PointerMove { position },
        InputEvent::PointerMove {
            position: Point::new(12.5, 24.0)
        }
    );
    assert_eq!(
        InputEvent::PointerPress { position },
        InputEvent::PointerPress { position }
    );
    assert_eq!(
        InputEvent::PointerRelease { position },
        InputEvent::PointerRelease { position }
    );

    for key in [Key::Tab, Key::Enter, Key::Space] {
        let down = InputEvent::KeyDown {
            key,
            modifiers: Modifiers { shift: true },
        };
        let up = InputEvent::KeyUp {
            key,
            modifiers: Modifiers::default(),
        };
        assert_eq!(down, down);
        assert_eq!(up, up);
        assert_ne!(down, up);
    }
}
```

### Step 2：运行测试确认按预期失败

```bash
cargo test -p rgui-runtime --test input_events
```

Expected: 退出码非零，原因是 workspace 尚无 `rgui-runtime` 包及对应类型；不得提前创建实现来跳过失败确认。

### Step 3：创建 crate 与最小输入类型实现

在根 `Cargo.toml` 的 `members` 中插入 `"rgui-runtime"`，在 `[workspace.dependencies]` 中增加：

```toml
rgui-runtime = { path = "rgui-runtime", version = "0.1.0" }
```

创建 `rgui-runtime/Cargo.toml`：

```toml
[package]
name = "rgui-runtime"
description = "rgui 无窗口交互运行时：规范输入、命中路由、焦点与键盘激活基础"
version.workspace = true
edition.workspace = true
rust-version.workspace = true
publish.workspace = true

[lints]
workspace = true

[dependencies]
rgui-graphics-core.workspace = true
rgui-lang.workspace = true
```

创建 `rgui-runtime/src/input.rs`：

```rust
use rgui_graphics_core::Point;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Key {
    Tab,
    Enter,
    Space,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Modifiers {
    pub shift: bool,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum InputEvent {
    PointerMove { position: Point },
    PointerPress { position: Point },
    PointerRelease { position: Point },
    KeyDown { key: Key, modifiers: Modifiers },
    KeyUp { key: Key, modifiers: Modifiers },
}
```

创建 `rgui-runtime/src/lib.rs`：

```rust
mod input;

pub use input::{InputEvent, Key, Modifiers};
```

### Step 4：复跑测试与静态检查

```bash
cargo test -p rgui-runtime --test input_events
cargo clippy -p rgui-runtime --all-targets --all-features -- -D warnings
```

Expected: 输入测试全部通过，Clippy 退出码为 `0`。

### Step 5：检查点

- [x] `rgui-runtime` 已注册为 workspace 成员。
- [x] crate 正常依赖只有 `rgui-lang` 与 `rgui-graphics-core`。
- [x] `InputEvent`、`Key`、`Modifiers` 的派生与字段符合规格。

## Task 2：实现布局同步、指针点击状态机与事件冒泡

**Files:**

- Create: `rgui-runtime/src/runtime.rs`
- Modify: `rgui-runtime/src/lib.rs`
- Create: `rgui-runtime/tests/support/mod.rs`
- Create: `rgui-runtime/tests/pointer_routing.rs`

### Step 1：创建测试辅助与失败的指针路由测试

创建 `rgui-runtime/tests/support/mod.rs`：

```rust
#![allow(dead_code)]

use rgui_graphics_core::{Point, RenderTarget};
use rgui_lang::{style, EventBinding, StyleSheet, Tag, ViewNode};
use rgui_runtime::{InputEvent, Key, Modifiers};

pub const VIEWPORT: RenderTarget = RenderTarget::new(200, 120);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TestEvent {
    Target,
    TargetSecond,
    Parent,
    Root,
    Other,
    Container,
    ButtonA,
    ButtonB,
    ButtonC,
    OuterButton,
    InnerButton,
}

pub fn pointer_move(x: f32, y: f32) -> InputEvent {
    InputEvent::PointerMove {
        position: Point::new(x, y),
    }
}

pub fn press(x: f32, y: f32) -> InputEvent {
    InputEvent::PointerPress {
        position: Point::new(x, y),
    }
}

pub fn release(x: f32, y: f32) -> InputEvent {
    InputEvent::PointerRelease {
        position: Point::new(x, y),
    }
}

pub fn tab(shift: bool) -> InputEvent {
    InputEvent::KeyDown {
        key: Key::Tab,
        modifiers: Modifiers { shift },
    }
}

pub fn tab_up(shift: bool) -> InputEvent {
    InputEvent::KeyUp {
        key: Key::Tab,
        modifiers: Modifiers { shift },
    }
}

pub fn enter_down() -> InputEvent {
    InputEvent::KeyDown {
        key: Key::Enter,
        modifiers: Modifiers::default(),
    }
}

pub fn enter_up() -> InputEvent {
    InputEvent::KeyUp {
        key: Key::Enter,
        modifiers: Modifiers::default(),
    }
}

pub fn space_down(shift: bool) -> InputEvent {
    InputEvent::KeyDown {
        key: Key::Space,
        modifiers: Modifiers { shift },
    }
}

pub fn space_up(shift: bool) -> InputEvent {
    InputEvent::KeyUp {
        key: Key::Space,
        modifiers: Modifiers { shift },
    }
}

pub fn invalid_points() -> [Point; 4] {
    [
        Point::new(f32::NAN, 20.0),
        Point::new(20.0, f32::INFINITY),
        Point::new(f32::NEG_INFINITY, 20.0),
        Point::new(f32::NAN, f32::INFINITY),
    ]
}

pub fn pointer_styles() -> StyleSheet {
    style! { "
        .app { width: 200px; height: 120px; padding: 8px; }
        .shell { width: 100px; height: 80px; padding: 4px; }
        .target { width: 60px; height: 40px; border-radius: 4px; }
        .other { width: 60px; height: 40px; }
        .transparent { width: 40px; height: 30px; }
        .zero { width: 0px; height: 0px; }
        .spacer { width: 200px; height: 150px; }
    " }
}

pub fn pointer_view() -> ViewNode<TestEvent> {
    pointer_view_with_target_click(TestEvent::Target)
}

pub fn pointer_view_with_target_click(message: TestEvent) -> ViewNode<TestEvent> {
    let target = ViewNode::new(Tag::Button)
        .class_str("target")
        .event(EventBinding {
            name: "click",
            message,
        })
        .event(EventBinding {
            name: "focus",
            message: TestEvent::TargetSecond,
        })
        .event(EventBinding {
            name: "click",
            message: TestEvent::TargetSecond,
        });
    let shell = ViewNode::new(Tag::Panel)
        .class_str("shell")
        .event(EventBinding {
            name: "click",
            message: TestEvent::Parent,
        })
        .extend_child(target);
    let other = ViewNode::new(Tag::Panel)
        .class_str("other")
        .event(EventBinding {
            name: "click",
            message: TestEvent::Other,
        });
    ViewNode::new(Tag::Column)
        .class_str("app")
        .event(EventBinding {
            name: "click",
            message: TestEvent::Root,
        })
        .extend_child(shell)
        .extend_child(other)
}

pub fn transparent_and_zero_view() -> ViewNode<TestEvent> {
    let transparent = ViewNode::new(Tag::Panel)
        .class_str("transparent")
        .event(EventBinding {
            name: "click",
            message: TestEvent::Other,
        });
    let zero = ViewNode::new(Tag::Panel)
        .class_str("zero")
        .event(EventBinding {
            name: "click",
            message: TestEvent::Target,
        });
    ViewNode::new(Tag::Column)
        .class_str("app")
        .event(EventBinding {
            name: "click",
            message: TestEvent::Root,
        })
        .event(EventBinding {
            name: "click",
            message: TestEvent::Parent,
        })
        .extend_child(transparent)
        .extend_child(zero)
}

pub fn offscreen_target_view() -> ViewNode<TestEvent> {
    let spacer = ViewNode::new(Tag::Panel).class_str("spacer");
    let target = ViewNode::new(Tag::Button)
        .class_str("target")
        .event(EventBinding {
            name: "click",
            message: TestEvent::Target,
        });
    ViewNode::new(Tag::Column)
        .class_str("app")
        .event(EventBinding {
            name: "click",
            message: TestEvent::Root,
        })
        .extend_child(spacer)
        .extend_child(target)
}
```

创建 `rgui-runtime/tests/pointer_routing.rs`：

```rust
mod support;

use rgui_runtime::InteractionRuntime;
use support::{
    invalid_points, offscreen_target_view, pointer_move, pointer_styles, pointer_view,
    pointer_view_with_target_click, press, release, transparent_and_zero_view, TestEvent,
    VIEWPORT,
};

fn runtime() -> InteractionRuntime<TestEvent> {
    InteractionRuntime::new(pointer_view(), &pointer_styles(), VIEWPORT)
}

#[test]
fn press_and_release_same_target_emit_click_bubbles_in_order() {
    let mut runtime = runtime();

    assert!(runtime.dispatch(press(20.0, 20.0)).is_empty());
    assert_eq!(
        runtime.dispatch(release(20.0, 20.0)),
        vec![
            TestEvent::Target,
            TestEvent::TargetSecond,
            TestEvent::Parent,
            TestEvent::Root,
        ]
    );
    assert!(runtime.dispatch(release(20.0, 20.0)).is_empty());
}

#[test]
fn sibling_targets_route_to_the_node_hit_by_layout() {
    let mut runtime = runtime();

    assert!(runtime.dispatch(press(20.0, 100.0)).is_empty());
    assert_eq!(
        runtime.dispatch(release(20.0, 100.0)),
        vec![TestEvent::Other, TestEvent::Root]
    );

    assert!(runtime.dispatch(press(20.0, 20.0)).is_empty());
    assert_eq!(
        runtime.dispatch(release(20.0, 20.0)),
        vec![
            TestEvent::Target,
            TestEvent::TargetSecond,
            TestEvent::Parent,
            TestEvent::Root,
        ]
    );
}

#[test]
fn pointer_move_is_inert_and_preserves_pressed_state() {
    let mut runtime = runtime();

    assert!(runtime.dispatch(press(20.0, 20.0)).is_empty());
    assert!(runtime.dispatch(pointer_move(80.0, 50.0)).is_empty());
    assert_eq!(
        runtime.dispatch(release(20.0, 20.0)),
        vec![
            TestEvent::Target,
            TestEvent::TargetSecond,
            TestEvent::Parent,
            TestEvent::Root,
        ]
    );
}

#[test]
fn release_without_press_or_after_mismatch_does_not_click() {
    let mut runtime = runtime();

    assert!(runtime.dispatch(release(20.0, 20.0)).is_empty());

    assert!(runtime.dispatch(press(20.0, 20.0)).is_empty());
    assert!(runtime.dispatch(release(80.0, 50.0)).is_empty());
    assert!(runtime.dispatch(release(20.0, 20.0)).is_empty());

    assert!(runtime.dispatch(press(20.0, 20.0)).is_empty());
    assert!(runtime.dispatch(release(250.0, 150.0)).is_empty());
    assert!(runtime.dispatch(release(20.0, 20.0)).is_empty());
}

#[test]
fn valid_presses_replace_or_clear_previous_pressed_target() {
    let mut runtime = runtime();

    assert!(runtime.dispatch(press(20.0, 20.0)).is_empty());
    assert!(runtime.dispatch(press(20.0, 100.0)).is_empty());
    assert!(runtime.dispatch(release(20.0, 20.0)).is_empty());

    assert!(runtime.dispatch(press(20.0, 20.0)).is_empty());
    assert!(runtime.dispatch(press(250.0, 150.0)).is_empty());
    assert!(runtime.dispatch(release(20.0, 20.0)).is_empty());
}

#[test]
fn nonfinite_pointer_events_do_not_disturb_pressed_state() {
    let mut runtime = runtime();

    assert!(runtime.dispatch(press(20.0, 20.0)).is_empty());
    for position in invalid_points() {
        assert!(
            runtime
                .dispatch(rgui_runtime::InputEvent::PointerMove { position })
                .is_empty()
        );
        assert!(
            runtime
                .dispatch(rgui_runtime::InputEvent::PointerPress { position })
                .is_empty()
        );
        assert!(
            runtime
                .dispatch(rgui_runtime::InputEvent::PointerRelease { position })
                .is_empty()
        );
    }
    assert_eq!(
        runtime.dispatch(release(20.0, 20.0)),
        vec![
            TestEvent::Target,
            TestEvent::TargetSecond,
            TestEvent::Parent,
            TestEvent::Root,
        ]
    );
}

#[test]
fn sync_clears_pressed_state_and_routes_with_new_view_bindings() {
    let mut runtime = runtime();

    assert!(runtime.dispatch(press(20.0, 20.0)).is_empty());
    runtime.sync(pointer_view(), &pointer_styles(), VIEWPORT);
    assert!(runtime.dispatch(release(20.0, 20.0)).is_empty());

    runtime.sync(
        pointer_view_with_target_click(TestEvent::Other),
        &pointer_styles(),
        VIEWPORT,
    );
    assert!(runtime.dispatch(press(20.0, 20.0)).is_empty());
    assert_eq!(
        runtime.dispatch(release(20.0, 20.0)),
        vec![
            TestEvent::Other,
            TestEvent::TargetSecond,
            TestEvent::Parent,
            TestEvent::Root,
        ]
    );
}

#[test]
fn transparent_nodes_remain_hittable_and_zero_size_nodes_are_skipped() {
    let mut runtime = InteractionRuntime::new(
        transparent_and_zero_view(),
        &pointer_styles(),
        VIEWPORT,
    );

    assert!(runtime.dispatch(press(20.0, 20.0)).is_empty());
    assert_eq!(
        runtime.dispatch(release(20.0, 20.0)),
        vec![
            TestEvent::Other,
            TestEvent::Root,
            TestEvent::Parent,
        ]
    );

    assert!(runtime.dispatch(press(20.0, 40.0)).is_empty());
    assert_eq!(
        runtime.dispatch(release(20.0, 40.0)),
        vec![TestEvent::Root, TestEvent::Parent]
    );
}

#[test]
fn offscreen_target_is_not_hit_and_does_not_emit_its_binding() {
    let mut runtime =
        InteractionRuntime::new(offscreen_target_view(), &pointer_styles(), VIEWPORT);

    assert!(runtime.dispatch(press(20.0, 100.0)).is_empty());
    assert_eq!(
        runtime.dispatch(release(20.0, 100.0)),
        vec![TestEvent::Root]
    );
}
```

### Step 2：运行测试确认按预期失败

```bash
cargo test -p rgui-runtime --test pointer_routing
```

Expected: 退出码非零，`InteractionRuntime` 尚未实现。

### Step 3：实现 `InteractionRuntime` 同步与指针路由核心

创建 `rgui-runtime/src/runtime.rs`（本任务先完成布局同步与指针路径，焦点与键盘在 Task 3 接入）：

```rust
use rgui_graphics_core::RenderTarget;
use rgui_lang::{
    compute_layout, LayoutNodeId, LayoutTree, StyleSheet, ViewNode,
};

use crate::InputEvent;

#[derive(Debug, Clone)]
struct PressedNode {
    revision: u64,
    target: LayoutNodeId,
}

pub struct InteractionRuntime<M> {
    view: ViewNode<M>,
    layout: LayoutTree,
    revision: u64,
    pressed: Option<PressedNode>,
}

impl<M> InteractionRuntime<M> {
    #[must_use]
    pub fn new(view: ViewNode<M>, sheet: &StyleSheet, target: RenderTarget) -> Self {
        let layout = compute_layout(&view, sheet, target);
        Self {
            view,
            layout,
            revision: 1,
            pressed: None,
        }
    }

    pub fn sync(&mut self, view: ViewNode<M>, sheet: &StyleSheet, target: RenderTarget) {
        let layout = compute_layout(&view, sheet, target);
        self.revision = self.revision.saturating_add(1);
        self.pressed = None;
        self.view = view;
        self.layout = layout;
    }

    #[must_use]
    pub fn layout(&self) -> &LayoutTree {
        &self.layout
    }
}

impl<M: Clone> InteractionRuntime<M> {
    pub fn dispatch(&mut self, event: InputEvent) -> Vec<M> {
        match event {
            InputEvent::PointerMove { position: _ } => Vec::new(),
            InputEvent::PointerPress { position } => {
                if !position.is_finite() {
                    return Vec::new();
                }
                self.pressed = self.layout.hit_test(position).map(|target| PressedNode {
                    revision: self.revision,
                    target,
                });
                Vec::new()
            }
            InputEvent::PointerRelease { position } => {
                if !position.is_finite() {
                    return Vec::new();
                }
                let Some(pressed) = self.pressed.take() else {
                    return Vec::new();
                };
                if pressed.revision != self.revision {
                    return Vec::new();
                }
                let Some(released) = self.layout.hit_test(position) else {
                    return Vec::new();
                };
                if released != pressed.target {
                    return Vec::new();
                }
                click_messages(&self.view, &self.layout, released)
            }
            InputEvent::KeyDown { .. } | InputEvent::KeyUp { .. } => Vec::new(),
        }
    }
}

fn click_messages<M: Clone>(
    view: &ViewNode<M>,
    layout: &LayoutTree,
    start: LayoutNodeId,
) -> Vec<M> {
    let mut messages = Vec::new();
    let mut current = Some(start);
    while let Some(id) = current {
        let Some(layout_node) = layout.node(id) else {
            break;
        };
        if let Some(view_node) = view_at_path(view, &layout_node.source_path) {
            messages.extend(
                view_node
                    .events
                    .iter()
                    .filter(|binding| binding.name == "click")
                    .map(|binding| binding.message.clone()),
            );
        }
        current = layout.parent(id);
    }
    messages
}

fn view_at_path<'a, M>(
    root: &'a ViewNode<M>,
    source_path: &[usize],
) -> Option<&'a ViewNode<M>> {
    let mut current = root;
    for index in source_path {
        current = current.children.get(*index)?;
    }
    Some(current)
}
```

在 `rgui-runtime/src/lib.rs` 中增加运行时导出：

```rust
mod input;
mod runtime;

pub use input::{InputEvent, Key, Modifiers};
pub use runtime::InteractionRuntime;
```

说明：Task 2 的 `KeyDown` 分支先保持空输出，因为此时尚未接入焦点；测试仅覆盖本任务已实现的输入类型和指针行为。

### Step 4：复跑指针测试与静态检查

```bash
cargo test -p rgui-runtime --test input_events --test pointer_routing
cargo clippy -p rgui-runtime --all-targets --all-features -- -D warnings
```

Expected: 两组测试全部通过，Clippy 退出码为 `0`。

### Step 5：检查点

- [x] 点击仅在相同修订、相同命中节点上形成一次。
- [x] 非有限输入不改变按下次态；有效移动不改变按下次态。
- [x] 事件按目标到根、节点内原始绑定顺序过滤 `click`。
- [x] 无命中、错位释放、新按下替换、跨 `sync` 均不产生错误点击。
- [x] 透明节点可命中，零尺寸与视口外节点不产生自身绑定。

## Task 3：实现可见 `Button` 焦点、重新布局复核与键盘激活

**Files:**

- Modify: `rgui-runtime/src/runtime.rs`
- Create: `rgui-runtime/tests/focus_keyboard.rs`

### Step 1：先写失败的焦点与键盘测试

创建 `rgui-runtime/tests/focus_keyboard.rs`：

```rust
mod support;

use rgui_graphics_core::Point;
use rgui_lang::{style, EventBinding, LayoutNodeId, LayoutTree, StyleSheet, Tag, ViewNode};
use rgui_runtime::InteractionRuntime;
use support::{
    enter_down, enter_up, press, release, space_down, space_up, tab, tab_up, TestEvent, VIEWPORT,
};

fn rack_styles() -> StyleSheet {
    style! { "
        .rack { width: 200px; height: 120px; padding: 4px; }
        .item { width: 80px; height: 30px; }
        .hidden { width: 0px; height: 0px; }
        .large-button { width: 120px; height: 80px; padding: 4px; }
        .inner-hit { width: 40px; height: 20px; }
        .badge { width: 10px; height: 10px; }
        .prefixed { width: 20px; height: 10px; }
        .panel-middle { width: 80px; height: 30px; }
    " }
}

fn button(id: &str, class: &str, event: TestEvent) -> ViewNode<TestEvent> {
    ViewNode::new(Tag::Button)
        .class_str(class)
        .id(id)
        .event(EventBinding {
            name: "click",
            message: event,
        })
}

fn rack() -> ViewNode<TestEvent> {
    ViewNode::new(Tag::Column)
        .class_str("rack")
        .id("root")
        .extend_child(button("a", "item", TestEvent::ButtonA))
        .extend_child(button("b", "item", TestEvent::ButtonB))
        .extend_child(button("c", "item", TestEvent::ButtonC))
}

fn rack_with_badge() -> ViewNode<TestEvent> {
    let badge = ViewNode::new(Tag::Label).class_str("badge");
    ViewNode::new(Tag::Column)
        .class_str("rack")
        .id("root")
        .extend_child(button("a", "item", TestEvent::ButtonA).extend_child(badge))
        .extend_child(button("b", "item", TestEvent::ButtonB))
        .extend_child(button("c", "item", TestEvent::ButtonC))
}

fn rack_with_prefix() -> ViewNode<TestEvent> {
    let prefix = ViewNode::new(Tag::Label).class_str("prefixed");
    ViewNode::new(Tag::Column)
        .class_str("rack")
        .id("root")
        .extend_child(prefix)
        .extend_child(button("a", "item", TestEvent::ButtonA))
        .extend_child(button("b", "item", TestEvent::ButtonB))
        .extend_child(button("c", "item", TestEvent::ButtonC))
}

fn rack_with_changed_middle_id() -> ViewNode<TestEvent> {
    ViewNode::new(Tag::Column)
        .class_str("rack")
        .id("root")
        .extend_child(button("a", "item", TestEvent::ButtonA))
        .extend_child(button("changed", "item", TestEvent::ButtonB))
        .extend_child(button("c", "item", TestEvent::ButtonC))
}

fn rack_with_middle_tag_changed() -> ViewNode<TestEvent> {
    let middle = ViewNode::new(Tag::Panel)
        .class_str("panel-middle")
        .id("b")
        .event(EventBinding {
            name: "click",
            message: TestEvent::ButtonB,
        });
    ViewNode::new(Tag::Column)
        .class_str("rack")
        .id("root")
        .extend_child(button("a", "item", TestEvent::ButtonA))
        .extend_child(middle)
        .extend_child(button("c", "item", TestEvent::ButtonC))
}

fn rack_with_hidden_middle() -> ViewNode<TestEvent> {
    ViewNode::new(Tag::Column)
        .class_str("rack")
        .id("root")
        .extend_child(button("a", "item", TestEvent::ButtonA))
        .extend_child(button("b", "item hidden", TestEvent::ButtonB))
        .extend_child(button("c", "item", TestEvent::ButtonC))
}

fn rack_without_middle() -> ViewNode<TestEvent> {
    ViewNode::new(Tag::Column)
        .class_str("rack")
        .id("root")
        .extend_child(button("a", "item", TestEvent::ButtonA))
        .extend_child(button("c", "item", TestEvent::ButtonC))
}

fn single_button_rack() -> ViewNode<TestEvent> {
    ViewNode::new(Tag::Column)
        .class_str("rack")
        .extend_child(button("only", "item", TestEvent::ButtonA))
}

fn no_button_rack() -> ViewNode<TestEvent> {
    ViewNode::new(Tag::Column)
        .class_str("rack")
        .extend_child(ViewNode::new(Tag::Label).class_str("badge"))
}

fn nested_button_view() -> ViewNode<TestEvent> {
    let inner = ViewNode::new(Tag::Panel)
        .class_str("inner-hit")
        .event(EventBinding {
            name: "click",
            message: TestEvent::InnerButton,
        });
    let outer = button("outer", "large-button", TestEvent::OuterButton).extend_child(inner);
    let other = button("b", "item", TestEvent::ButtonB);
    ViewNode::new(Tag::Column)
        .class_str("rack")
        .id("root")
        .extend_child(outer)
        .extend_child(other)
}

fn id_at_path(layout: &LayoutTree, path: &[usize]) -> LayoutNodeId {
    layout
        .nodes()
        .iter()
        .find(|node| node.source_path == path)
        .unwrap_or_else(|| panic!("missing layout node at path {path:?}"))
        .id
}

fn center_of_path(layout: &LayoutTree, path: &[usize]) -> Point {
    let node = layout
        .nodes()
        .iter()
        .find(|node| node.source_path == path)
        .unwrap_or_else(|| panic!("missing layout node at path {path:?}"));
    Point::new(
        node.border_box.x + node.border_box.width / 2.0,
        node.border_box.y + node.border_box.height / 2.0,
    )
}

#[test]
fn tab_and_shift_tab_cycle_visible_buttons_in_preorder() {
    let mut runtime = InteractionRuntime::new(rack(), &rack_styles(), VIEWPORT);
    let first = id_at_path(runtime.layout(), &[0]);
    let second = id_at_path(runtime.layout(), &[1]);
    let third = id_at_path(runtime.layout(), &[2]);

    assert_eq!(runtime.focused_node(), None);
    assert!(runtime.dispatch(tab(false)).is_empty());
    assert_eq!(runtime.focused_node(), Some(first));
    assert!(runtime.dispatch(tab(false)).is_empty());
    assert_eq!(runtime.focused_node(), Some(second));
    assert!(runtime.dispatch(tab(false)).is_empty());
    assert_eq!(runtime.focused_node(), Some(third));
    assert!(runtime.dispatch(tab(false)).is_empty());
    assert_eq!(runtime.focused_node(), Some(first));

    assert!(runtime.dispatch(tab(true)).is_empty());
    assert_eq!(runtime.focused_node(), Some(third));
    assert!(runtime.dispatch(tab(true)).is_empty());
    assert_eq!(runtime.focused_node(), Some(second));
    assert!(runtime.dispatch(tab(true)).is_empty());
    assert_eq!(runtime.focused_node(), Some(first));
    assert!(runtime.dispatch(tab(true)).is_empty());
    assert_eq!(runtime.focused_node(), Some(third));

    assert!(runtime.dispatch(tab_up(false)).is_empty());
    assert_eq!(runtime.focused_node(), Some(third));
    assert!(runtime.dispatch(tab_up(true)).is_empty());
    assert_eq!(runtime.focused_node(), Some(third));
}

#[test]
fn tab_from_none_single_and_no_candidates_matches_specification() {
    let mut forward = InteractionRuntime::new(rack(), &rack_styles(), VIEWPORT);
    assert!(forward.dispatch(tab(false)).is_empty());
    assert_eq!(forward.focused_node(), Some(id_at_path(forward.layout(), &[0])));

    let mut backward = InteractionRuntime::new(rack(), &rack_styles(), VIEWPORT);
    assert!(backward.dispatch(tab(true)).is_empty());
    assert_eq!(backward.focused_node(), Some(id_at_path(backward.layout(), &[2])));

    let mut single = InteractionRuntime::new(single_button_rack(), &rack_styles(), VIEWPORT);
    let only = id_at_path(single.layout(), &[0]);
    assert!(single.dispatch(tab(false)).is_empty());
    assert_eq!(single.focused_node(), Some(only));
    assert!(single.dispatch(tab(true)).is_empty());
    assert_eq!(single.focused_node(), Some(only));

    let mut none = InteractionRuntime::new(no_button_rack(), &rack_styles(), VIEWPORT);
    assert!(none.dispatch(tab(false)).is_empty());
    assert_eq!(none.focused_node(), None);
    assert!(none.dispatch(tab(true)).is_empty());
    assert_eq!(none.focused_node(), None);
}

#[test]
fn invisible_buttons_are_excluded_from_focus_candidates() {
    let mut runtime = InteractionRuntime::new(
        ViewNode::new(Tag::Column)
            .class_str("rack")
            .extend_child(button("hidden", "item hidden", TestEvent::ButtonA))
            .extend_child(button("visible", "item", TestEvent::ButtonB)),
        &rack_styles(),
        VIEWPORT,
    );
    let visible = id_at_path(runtime.layout(), &[1]);
    let hidden = id_at_path(runtime.layout(), &[0]);
    assert!(!runtime.layout().node(hidden).unwrap().visible);

    assert!(runtime.dispatch(tab(false)).is_empty());
    assert_eq!(runtime.focused_node(), Some(visible));
    assert!(runtime.dispatch(tab(false)).is_empty());
    assert_eq!(runtime.focused_node(), Some(visible));
    assert!(runtime.dispatch(tab(true)).is_empty());
    assert_eq!(runtime.focused_node(), Some(visible));
}

#[test]
fn click_transfers_focus_to_nearest_visible_button_and_non_button_keeps_focus() {
    let mut runtime =
        InteractionRuntime::new(nested_button_view(), &rack_styles(), VIEWPORT);
    let outer = id_at_path(runtime.layout(), &[0]);
    let other = id_at_path(runtime.layout(), &[1]);

    assert!(runtime.dispatch(tab(false)).is_empty());
    assert_eq!(runtime.focused_node(), Some(outer));
    assert!(runtime.dispatch(tab(false)).is_empty());
    assert_eq!(runtime.focused_node(), Some(other));

    let inner_center = center_of_path(runtime.layout(), &[0, 0]);
    assert!(runtime.dispatch(press(inner_center.x, inner_center.y)).is_empty());
    assert_eq!(
        runtime.dispatch(release(inner_center.x, inner_center.y)),
        vec![
            TestEvent::InnerButton,
            TestEvent::OuterButton,
        ]
    );
    assert_eq!(runtime.focused_node(), Some(outer));

    assert!(runtime.dispatch(press(160.0, 20.0)).is_empty());
    assert!(runtime.dispatch(release(160.0, 20.0)).is_empty());
    assert_eq!(runtime.focused_node(), Some(outer));
}

#[test]
fn sync_preserves_focus_by_path_and_id_even_when_node_id_changes() {
    let mut runtime = InteractionRuntime::new(rack(), &rack_styles(), VIEWPORT);
    assert!(runtime.dispatch(tab(false)).is_empty());
    assert!(runtime.dispatch(tab(false)).is_empty());
    let old_focus = runtime.focused_node().unwrap();
    assert_eq!(
        runtime.layout().node(old_focus).unwrap().source_id.as_deref(),
        Some("b")
    );

    runtime.sync(rack_with_badge(), &rack_styles(), VIEWPORT);
    let new_focus = runtime.focused_node().unwrap();
    assert_ne!(old_focus, new_focus);
    assert_eq!(new_focus, id_at_path(runtime.layout(), &[1]));
    let node = runtime.layout().node(new_focus).unwrap();
    assert!(node.visible);
    assert_eq!(node.tag, Tag::Button);
    assert_eq!(node.source_id.as_deref(), Some("b"));
}

#[test]
fn sync_clears_focus_when_path_id_tag_visibility_or_existence_is_invalidated() {
    let cases: Vec<(&str, ViewNode<TestEvent>)> = vec![
        ("path shifted", rack_with_prefix()),
        ("source id changed", rack_with_changed_middle_id()),
        ("tag changed", rack_with_middle_tag_changed()),
        ("became invisible", rack_with_hidden_middle()),
        ("removed", rack_without_middle()),
    ];

    for (label, next_view) in cases {
        let mut runtime = InteractionRuntime::new(rack(), &rack_styles(), VIEWPORT);
        assert!(runtime.dispatch(tab(false)).is_empty(), "{label}");
        assert!(runtime.dispatch(tab(false)).is_empty(), "{label}");
        assert_eq!(
            runtime
                .layout()
                .node(runtime.focused_node().unwrap())
                .unwrap()
                .source_id
                .as_deref(),
            Some("b"),
            "{label}"
        );

        runtime.sync(next_view, &rack_styles(), VIEWPORT);
        assert_eq!(runtime.focused_node(), None, "{label}");
        assert!(runtime.dispatch(enter_down()).is_empty(), "{label}");
        assert!(runtime.dispatch(space_down(false)).is_empty(), "{label}");
    }
}

#[test]
fn enter_and_space_activate_focused_button_and_keyup_does_not_repeat() {
    let button = ViewNode::new(Tag::Button)
        .class_str("item")
        .id("a")
        .event(EventBinding {
            name: "click",
            message: TestEvent::ButtonA,
        })
        .event(EventBinding {
            name: "click",
            message: TestEvent::Parent,
        });
    let root = ViewNode::new(Tag::Column)
        .class_str("rack")
        .event(EventBinding {
            name: "click",
            message: TestEvent::Root,
        })
        .extend_child(button);
    let mut runtime = InteractionRuntime::new(root, &rack_styles(), VIEWPORT);
    let focused = id_at_path(runtime.layout(), &[0]);

    assert!(runtime.dispatch(tab(false)).is_empty());
    assert_eq!(runtime.focused_node(), Some(focused));
    assert_eq!(
        runtime.dispatch(enter_down()),
        vec![TestEvent::ButtonA, TestEvent::Parent, TestEvent::Root]
    );
    assert_eq!(runtime.focused_node(), Some(focused));
    assert!(runtime.dispatch(enter_up()).is_empty());
    assert_eq!(runtime.focused_node(), Some(focused));

    assert_eq!(
        runtime.dispatch(space_down(false)),
        vec![TestEvent::ButtonA, TestEvent::Parent, TestEvent::Root]
    );
    assert_eq!(
        runtime.dispatch(space_down(true)),
        vec![TestEvent::ButtonA, TestEvent::Parent, TestEvent::Root]
    );
    assert!(runtime.dispatch(space_up(false)).is_empty());
    assert_eq!(runtime.focused_node(), Some(focused));
}

#[test]
fn keyboard_activation_keeps_pointer_press_state_intact() {
    let mut runtime = InteractionRuntime::new(rack(), &rack_styles(), VIEWPORT);
    let center = center_of_path(runtime.layout(), &[0]);

    assert!(runtime.dispatch(tab(false)).is_empty());
    assert!(runtime.dispatch(press(center.x, center.y)).is_empty());
    assert_eq!(runtime.dispatch(enter_down()), vec![TestEvent::ButtonA]);
    assert_eq!(runtime.dispatch(release(center.x, center.y)), vec![TestEvent::ButtonA]);
}

#[test]
fn keyboard_activation_without_focus_is_inert() {
    let mut runtime = InteractionRuntime::new(rack(), &rack_styles(), VIEWPORT);
    assert!(runtime.dispatch(enter_down()).is_empty());
    assert!(runtime.dispatch(space_down(false)).is_empty());
    assert!(runtime.dispatch(space_down(true)).is_empty());
    assert_eq!(runtime.focused_node(), None);
}
```

### Step 2：运行测试确认按预期失败

```bash
cargo test -p rgui-runtime --test focus_keyboard
```

Expected: 退出码非零，`focused_node` 尚不存在且 `Tab`/`Enter`/`Space` 尚未实现。

### Step 3：实现焦点快照、焦点遍历、sync 复核与键盘激活

在 `rgui-runtime/src/runtime.rs` 中扩展到以下完整逻辑。关键实现如下：

```rust
use rgui_graphics_core::RenderTarget;
use rgui_lang::{
    compute_layout, LayoutNode, LayoutNodeId, LayoutTree, StyleSheet, Tag, ViewNode,
};

use crate::{InputEvent, Key};

#[derive(Debug, Clone)]
struct PressedNode {
    revision: u64,
    target: LayoutNodeId,
}

#[derive(Debug, Clone)]
struct FocusSnapshot {
    node: LayoutNodeId,
    source_path: Vec<usize>,
    source_id: Option<String>,
}

impl FocusSnapshot {
    fn from_node(node: &LayoutNode) -> Self {
        Self {
            node: node.id,
            source_path: node.source_path.clone(),
            source_id: node.source_id.clone(),
        }
    }
}

pub struct InteractionRuntime<M> {
    view: ViewNode<M>,
    layout: LayoutTree,
    revision: u64,
    pressed: Option<PressedNode>,
    focus: Option<FocusSnapshot>,
}

impl<M> InteractionRuntime<M> {
    #[must_use]
    pub fn new(view: ViewNode<M>, sheet: &StyleSheet, target: RenderTarget) -> Self {
        let layout = compute_layout(&view, sheet, target);
        Self {
            view,
            layout,
            revision: 1,
            pressed: None,
            focus: None,
        }
    }

    pub fn sync(&mut self, view: ViewNode<M>, sheet: &StyleSheet, target: RenderTarget) {
        let layout = compute_layout(&view, sheet, target);
        let focus = self.focus.as_ref().and_then(|previous| {
            layout
                .nodes()
                .iter()
                .find(|node| {
                    node.source_path == previous.source_path
                        && node.visible
                        && node.tag == Tag::Button
                        && node.source_id == previous.source_id
                })
                .map(FocusSnapshot::from_node)
        });
        self.revision = self.revision.saturating_add(1);
        self.pressed = None;
        self.focus = focus;
        self.view = view;
        self.layout = layout;
    }

    #[must_use]
    pub fn layout(&self) -> &LayoutTree {
        &self.layout
    }

    #[must_use]
    pub fn focused_node(&self) -> Option<LayoutNodeId> {
        self.focus.as_ref().map(|focus| focus.node)
    }
}

impl<M: Clone> InteractionRuntime<M> {
    pub fn dispatch(&mut self, event: InputEvent) -> Vec<M> {
        match event {
            InputEvent::PointerMove { position: _ } => Vec::new(),
            InputEvent::PointerPress { position } => {
                if !position.is_finite() {
                    return Vec::new();
                }
                self.pressed = self.layout.hit_test(position).map(|target| PressedNode {
                    revision: self.revision,
                    target,
                });
                Vec::new()
            }
            InputEvent::PointerRelease { position } => {
                if !position.is_finite() {
                    return Vec::new();
                }
                let Some(pressed) = self.pressed.take() else {
                    return Vec::new();
                };
                if pressed.revision != self.revision {
                    return Vec::new();
                }
                let Some(released) = self.layout.hit_test(position) else {
                    return Vec::new();
                };
                if released != pressed.target {
                    return Vec::new();
                }
                if let Some(focus) = nearest_visible_button(&self.layout, released) {
                    self.focus = Some(focus);
                }
                click_messages(&self.view, &self.layout, released)
            }
            InputEvent::KeyDown { key, modifiers } => match key {
                Key::Tab => {
                    self.move_focus(modifiers.shift);
                    Vec::new()
                }
                Key::Enter | Key::Space => {
                    let Some(target) = self.active_button() else {
                        return Vec::new();
                    };
                    click_messages(&self.view, &self.layout, target)
                }
            },
            InputEvent::KeyUp { key: _, modifiers: _ } => Vec::new(),
        }
    }

    fn active_button(&mut self) -> Option<LayoutNodeId> {
        let id = self.focused_node()?;
        let Some(node) = self.layout.node(id) else {
            self.focus = None;
            return None;
        };
        if node.visible && node.tag == Tag::Button {
            Some(id)
        } else {
            self.focus = None;
            None
        }
    }

    fn move_focus(&mut self, backward: bool) {
        let candidates = focus_candidates(&self.layout);
        if candidates.is_empty() {
            self.focus = None;
            return;
        }
        let current = self
            .focus
            .as_ref()
            .and_then(|focus| candidates.iter().position(|candidate| *candidate == focus.node));
        let next = match (current, backward) {
            (Some(index), false) => candidates[(index + 1) % candidates.len()],
            (Some(0), true) => candidates[candidates.len() - 1],
            (Some(index), true) => candidates[index - 1],
            (None, false) => candidates[0],
            (None, true) => candidates[candidates.len() - 1],
        };
        self.focus = self.layout.node(next).map(FocusSnapshot::from_node);
    }
}

fn nearest_visible_button(layout: &LayoutTree, start: LayoutNodeId) -> Option<FocusSnapshot> {
    let mut current = Some(start);
    while let Some(id) = current {
        let node = layout.node(id)?;
        if node.visible && node.tag == Tag::Button {
            return Some(FocusSnapshot::from_node(node));
        }
        current = node.parent;
    }
    None
}

fn focus_candidates(layout: &LayoutTree) -> Vec<LayoutNodeId> {
    let mut result = Vec::new();
    let mut stack = vec![layout.root()];
    while let Some(id) = stack.pop() {
        let Some(node) = layout.node(id) else {
            continue;
        };
        if node.visible && node.tag == Tag::Button {
            result.push(id);
        }
        if let Some(children) = layout.children(id) {
            for child in children.iter().rev() {
                stack.push(*child);
            }
        }
    }
    result
}
```

保留 Task 2 已实现的 `click_messages` 与 `view_at_path`。核对两个细节：

1. `PointerRelease` 在取出并确认匹配后先转移焦点，再收集冒泡消息；无匹配时焦点不变。
2. `sync` 只按旧 `source_path + source_id` 查找同一节点且要求新节点 `visible && tag == Tag::Button`；找不到时将焦点置为 `None`，不会自动选择其他按钮。

### Step 4：复跑焦点与全部运行时测试

```bash
cargo test -p rgui-runtime
cargo clippy -p rgui-runtime --all-targets --all-features -- -D warnings
```

Expected: 所有运行时测试通过，Clippy 退出码为 `0`。

### Step 5：检查点

- [x] `Tab` 与 `Shift+Tab` 按布局先序回绕；无焦点选首/尾，单候选保持，无候选清空。
- [x] 仅可见 `Button` 进入焦点候选，`KeyUp(Tab)` 不改焦点。
- [x] 成功点击转移焦点到目标到根路径最近的可见 `Button`，非按钮路径保持焦点。
- [x] `sync` 仅按同一 `source_path + source_id` 保留焦点，否则清除且不自动转移。
- [x] `KeyDown(Enter/Space)` 执行 `click` 冒泡；不改焦点与按下次态；`KeyUp` 不重复激活。

## Task 4：补充确定性重放与失败路径回归

**Files:**

- Create: `rgui-runtime/tests/replay.rs`

### Step 1：先写确定性重放测试

创建 `rgui-runtime/tests/replay.rs`：

```rust
mod support;

use rgui_lang::{LayoutNodeId, LayoutTree};
use rgui_runtime::{InputEvent, InteractionRuntime};
use support::{
    enter_down, enter_up, invalid_points, pointer_move, pointer_styles, pointer_view,
    pointer_view_with_target_click, press, release, space_down, space_up, tab, TestEvent,
    VIEWPORT,
};

#[derive(Debug, Clone, PartialEq)]
struct StepSnapshot {
    messages: Vec<TestEvent>,
    focus: Option<LayoutNodeId>,
    layout: LayoutTree,
}

fn push_step(
    history: &mut Vec<StepSnapshot>,
    runtime: &mut InteractionRuntime<TestEvent>,
    event: InputEvent,
) {
    let messages = runtime.dispatch(event);
    history.push(StepSnapshot {
        messages,
        focus: runtime.focused_node(),
        layout: runtime.layout().clone(),
    });
}

fn deterministic_script() -> Vec<StepSnapshot> {
    let mut runtime = InteractionRuntime::new(pointer_view(), &pointer_styles(), VIEWPORT);
    let mut history = Vec::new();

    push_step(&mut history, &mut runtime, tab(false));
    push_step(&mut history, &mut runtime, press(20.0, 20.0));
    push_step(&mut history, &mut runtime, enter_down());
    push_step(&mut history, &mut runtime, release(20.0, 20.0));
    push_step(&mut history, &mut runtime, enter_up());
    push_step(&mut history, &mut runtime, pointer_move(80.0, 50.0));
    push_step(&mut history, &mut runtime, press(250.0, 150.0));
    push_step(&mut history, &mut runtime, release(20.0, 20.0));

    runtime.sync(
        pointer_view_with_target_click(TestEvent::Other),
        &pointer_styles(),
        VIEWPORT,
    );
    push_step(&mut history, &mut runtime, space_down(false));
    for position in invalid_points() {
        push_step(
            &mut history,
            &mut runtime,
            InputEvent::PointerMove { position },
        );
        push_step(
            &mut history,
            &mut runtime,
            InputEvent::PointerPress { position },
        );
        push_step(
            &mut history,
            &mut runtime,
            InputEvent::PointerRelease { position },
        );
    }
    push_step(&mut history, &mut runtime, space_up(false));

    history
}

#[test]
fn identical_scripts_on_independent_runtimes_produce_identical_snapshots() {
    let first = deterministic_script();
    let second = deterministic_script();

    assert_eq!(first, second);
    assert_eq!(
        first[2].messages,
        vec![
            TestEvent::Target,
            TestEvent::TargetSecond,
            TestEvent::Parent,
            TestEvent::Root,
        ]
    );
    assert_eq!(
        first[3].messages,
        vec![
            TestEvent::Target,
            TestEvent::TargetSecond,
            TestEvent::Parent,
            TestEvent::Root,
        ]
    );
    assert_eq!(
        first[8].messages,
        vec![
            TestEvent::Other,
            TestEvent::TargetSecond,
            TestEvent::Parent,
            TestEvent::Root,
        ]
    );
    assert!(first[0].focus.is_some());
    assert!(first[7].layout.node(first[7].focus.unwrap()).is_some());
}

fn boundary_script() -> Vec<StepSnapshot> {
    let mut runtime = InteractionRuntime::new(pointer_view(), &pointer_styles(), VIEWPORT);
    let mut history = Vec::new();

    push_step(&mut history, &mut runtime, release(20.0, 20.0));
    push_step(&mut history, &mut runtime, press(20.0, 20.0));
    push_step(&mut history, &mut runtime, release(80.0, 50.0));
    push_step(&mut history, &mut runtime, press(250.0, 150.0));
    push_step(&mut history, &mut runtime, release(250.0, 150.0));
    push_step(&mut history, &mut runtime, enter_down());
    for position in invalid_points() {
        push_step(
            &mut history,
            &mut runtime,
            InputEvent::PointerPress { position },
        );
        push_step(
            &mut history,
            &mut runtime,
            InputEvent::PointerRelease { position },
        );
    }
    runtime.sync(pointer_view_with_target_click(TestEvent::Other), &pointer_styles(), VIEWPORT);
    push_step(&mut history, &mut runtime, enter_down());
    push_step(&mut history, &mut runtime, space_down(true));
    history
}

#[test]
fn boundary_and_failure_scripts_are_repeatable_and_emit_no_spurious_messages() {
    let first = boundary_script();
    let second = boundary_script();

    assert_eq!(first, second);
    assert!(first.iter().all(|step| step.messages.is_empty()));
    assert!(first.iter().all(|step| step.focus.is_none()));
}
```

### Step 2：运行重放测试

```bash
cargo test -p rgui-runtime --test replay
```

Expected: 若 Task 2、Task 3 已完成且实现正确，测试应通过；若失败，按失败断言修正实现而不是放宽确定性断言。

### Step 3：检查点

- [x] 两个独立实例的逐步消息、焦点与完整布局逐项相等。
- [x] 无效、错位、离屏与非有限序列重复执行结果一致且不 panic。
- [x] 测试不依赖时钟、随机数、线程调度或无序容器。

## Task 5：在垂直切片新增无窗口交互会话

**Files:**

- Modify: `apps/rgui-vertical-slice/Cargo.toml`
- Modify: `apps/rgui-vertical-slice/src/lib.rs`
- Create: `apps/rgui-vertical-slice/tests/interaction_session.rs`

### Step 1：先写失败的垂直切片会话集成测试

创建 `apps/rgui-vertical-slice/tests/interaction_session.rs`：

```rust
use rgui_component_button::ButtonEvent;
use rgui_component_counter_card::CounterCardEvent;
use rgui_graphics_core::{Color, DisplayList, DrawCommand, Rect};
use rgui_lang::Tag;
use rgui_runtime::{InputEvent, Key, Modifiers};
use rgui_vertical_slice::VerticalSliceSession;

fn tab(shift: bool) -> InputEvent {
    InputEvent::KeyDown {
        key: Key::Tab,
        modifiers: Modifiers { shift },
    }
}

fn key_down(key: Key) -> InputEvent {
    InputEvent::KeyDown {
        key,
        modifiers: Modifiers::default(),
    }
}

fn key_up(key: Key) -> InputEvent {
    InputEvent::KeyUp {
        key,
        modifiers: Modifiers::default(),
    }
}

fn find_button(session: &VerticalSliceSession) -> (rgui_lang::LayoutNodeId, Rect, rgui_graphics_core::Point) {
    let node = session
        .layout()
        .nodes()
        .iter()
        .find(|node| node.visible && node.tag == Tag::Button)
        .expect("vertical slice must contain a visible Button");
    let center = rgui_graphics_core::Point::new(
        node.border_box.x + node.border_box.width / 2.0,
        node.border_box.y + node.border_box.height / 2.0,
    );
    (node.id, node.border_box, center)
}

fn has_fill(list: &DisplayList, rect: Rect, color: Color) -> bool {
    list.commands.iter().any(|command| {
        matches!(
            command,
            DrawCommand::FillRect(fill) if fill.rect == rect && fill.color == color
        )
    })
}

#[test]
fn pointer_click_on_real_button_geometry_updates_state_focus_and_display_list() {
    let mut session = VerticalSliceSession::new();
    let (_, button_box, center) = find_button(&session);
    assert_eq!(session.state().button.count, 0);
    assert_eq!(session.focused_node(), None);
    assert!(has_fill(
        &session.display_list(),
        button_box,
        Color::rgb(37, 99, 235)
    ));

    let press_event = InputEvent::PointerPress { position: center };
    let release_event = InputEvent::PointerRelease { position: center };
    assert!(session.handle_input(press_event).is_empty());
    assert_eq!(
        session.handle_input(release_event),
        vec![CounterCardEvent {
            button: ButtonEvent::Activate
        }]
    );

    assert_eq!(session.state().button.count, 1);
    assert!(has_fill(
        &session.display_list(),
        button_box,
        Color::rgb(22, 163, 74)
    ));
    let focus = session.focused_node().expect("clicked button must be focused");
    let node = session.layout().node(focus).unwrap();
    assert!(node.visible);
    assert_eq!(node.tag, Tag::Button);
    assert_eq!(node.source_path, vec![0, 1]);
}

#[test]
fn keyboard_tab_enter_and_space_drive_session_and_preserve_focus_after_sync() {
    let mut session = VerticalSliceSession::default();
    let (button_id, _, _) = find_button(&session);

    assert!(session.handle_input(tab(false)).is_empty());
    assert_eq!(session.focused_node(), Some(button_id));

    assert_eq!(
        session.handle_input(key_down(Key::Enter)),
        vec![CounterCardEvent {
            button: ButtonEvent::Activate
        }]
    );
    assert_eq!(session.state().button.count, 1);
    let focus_after_enter = session.focused_node().unwrap();
    let node = session.layout().node(focus_after_enter).unwrap();
    assert!(node.visible);
    assert_eq!(node.tag, Tag::Button);

    assert!(session.handle_input(key_up(Key::Enter)).is_empty());
    assert_eq!(session.state().button.count, 1);

    let shifted_space = InputEvent::KeyDown {
        key: Key::Space,
        modifiers: Modifiers { shift: true },
    };
    assert_eq!(
        session.handle_input(shifted_space),
        vec![CounterCardEvent {
            button: ButtonEvent::Activate
        }]
    );
    assert_eq!(session.state().button.count, 2);
    assert!(session.handle_input(key_up(Key::Space)).is_empty());
    assert_eq!(session.state().button.count, 2);

    assert!(session.handle_input(tab(true)).is_empty());
    assert!(session.handle_input(tab(false)).is_empty());
    let single_focus = session.focused_node().unwrap();
    assert!(session.layout().node(single_focus).unwrap().visible);
}

#[test]
fn invalid_and_missed_pointer_input_does_not_change_session_state() {
    let mut session = VerticalSliceSession::new();
    let nan_press = InputEvent::PointerPress {
        position: rgui_graphics_core::Point::new(f32::NAN, 90.0),
    };
    let outside_press = InputEvent::PointerPress {
        position: rgui_graphics_core::Point::new(400.0, 300.0),
    };
    let outside_release = InputEvent::PointerRelease {
        position: rgui_graphics_core::Point::new(400.0, 300.0),
    };

    assert!(session.handle_input(nan_press).is_empty());
    assert!(session.handle_input(outside_press).is_empty());
    assert!(session.handle_input(outside_release).is_empty());
    assert_eq!(session.state().button.count, 0);
    assert_eq!(session.focused_node(), None);
}
```

说明：集成测试直接使用 `InputEvent::PointerPress/PointerRelease` 构造中心坐标，覆盖实际几何 `(32, 68, 180, 44)` 的中心 `(122, 90)`，同时保留既有 `vertical_slice.rs` 在 `(40, 80)` 的像素断言。

### Step 2：运行测试确认按预期失败

```bash
cargo test -p rgui-vertical-slice --test interaction_session
```

Expected: 退出码非零，`rgui-vertical-slice` 尚未依赖 `rgui-runtime`，`VerticalSliceSession` 尚不存在。

### Step 3：实现 `VerticalSliceSession` 并保持旧接口不变

在 `apps/rgui-vertical-slice/Cargo.toml` 的 `[dependencies]` 中增加：

```toml
rgui-runtime.workspace = true
```

修改 `apps/rgui-vertical-slice/src/lib.rs`，保留既有 `VerticalSlice` 全部代码并增加：

```rust
use rgui_component_counter_card::{
    display_list as counter_card_display_list, styles as counter_card_styles, update,
    view as counter_card_view, CounterCardEvent, CounterCardState,
};
use rgui_graphics_core::{DisplayList, RenderTarget};
use rgui_lang::{LayoutNodeId, LayoutTree};
use rgui_runtime::{InputEvent, InteractionRuntime};

pub struct VerticalSliceSession {
    state: CounterCardState,
    runtime: InteractionRuntime<CounterCardEvent>,
}

impl Default for VerticalSliceSession {
    fn default() -> Self {
        Self::new()
    }
}

impl VerticalSliceSession {
    #[must_use]
    pub fn new() -> Self {
        let state = CounterCardState::default();
        let runtime = InteractionRuntime::new(
            counter_card_view(&state),
            &counter_card_styles(),
            VIEWPORT,
        );
        Self { state, runtime }
    }

    #[must_use]
    pub fn state(&self) -> CounterCardState {
        self.state
    }

    #[must_use]
    pub fn display_list(&self) -> DisplayList {
        counter_card_display_list(&self.state, VIEWPORT)
    }

    #[must_use]
    pub fn layout(&self) -> &LayoutTree {
        self.runtime.layout()
    }

    #[must_use]
    pub fn focused_node(&self) -> Option<LayoutNodeId> {
        self.runtime.focused_node()
    }

    pub fn handle_input(&mut self, event: InputEvent) -> Vec<CounterCardEvent> {
        let messages = self.runtime.dispatch(event);
        let mut changed = false;
        for message in &messages {
            let before = self.state;
            update(&mut self.state, *message);
            changed |= self.state != before;
        }
        if changed {
            let view = counter_card_view(&self.state);
            let styles = counter_card_styles();
            self.runtime.sync(view, &styles, VIEWPORT);
        }
        messages
    }
}
```

核对既有 `VerticalSlice`：

- `pub const VIEWPORT` 保持不变。
- `VerticalSlice { pub state, display_list, dispatch }` 的字段与签名保持不变。
- `artifacts` 与 CPU/GPU 渲染入口保持不变。

### Step 4：复跑会话测试与既有垂直切片测试

```bash
cargo test -p rgui-vertical-slice
cargo run -p rgui-vertical-slice -- --backend both
cargo clippy -p rgui-vertical-slice --all-targets --all-features -- -D warnings
```

Expected: 新旧垂直切片测试全部通过，CPU/GPU 出图命令在可用后端上成功；若 GPU 返回既有显式 `GpuUnavailable`，保留原始输出并记录为环境限制，不能伪报 GPU 已执行。

### Step 5：检查点

- [x] `VerticalSliceSession` 将输入交给运行时，按顺序应用消息，状态变化后重建视图并同步布局。
- [x] 真实按钮几何点击驱动计数与按钮颜色变化。
- [x] `Tab`、`Shift+Tab`、`Enter`、`Space` 可驱动计数，状态同步后焦点仍有效。
- [x] 既有 `VerticalSlice` API 与 CPU/GPU 渲染契约回归通过。

## Task 6：依赖治理、交互运行时文档与蓝图证据

**Files:**

- Modify: `tools/rgui-workspace-checks/tests/runtime_dependencies.rs`
- Modify: `tools/rgui-workspace-checks/tests/dependency_policy.rs`
- Create: `docs/interaction-runtime.md`
- Modify: `docs/architecture.md`
- Modify: `docs/framework-blueprint.md`
- Modify: `docs/verification.md`（在 Task 7 实际运行后回写实测结果）

### Step 1：先更新并运行依赖策略测试

在 `tools/rgui-workspace-checks/tests/runtime_dependencies.rs` 中：

1. 把 `"rgui-runtime"` 加入 `runtime_roots`。
2. 增加运行期专用断言：

```rust
#[test]
fn runtime_depends_only_on_language_and_graphics_core_closure() {
    let metadata = workspace_metadata();
    let runtime_closure =
        runtime_closure_without_proc_macro_children(&metadata, &["rgui-runtime"]);

    assert!(runtime_closure.contains("rgui-lang"));
    assert!(runtime_closure.contains("rgui-graphics-core"));
    for forbidden in [
        "rgui-graphics-cpu",
        "rgui-graphics-gpu",
        "rgui-component-panel",
        "rgui-component-button",
        "rgui-component-counter-card",
        "rgui-vertical-slice",
        "rgui-workspace-checks",
    ] {
        assert!(
            !runtime_closure.contains(forbidden),
            "rgui-runtime must not depend on {forbidden}"
        );
    }

    let runtime = metadata
        .packages
        .iter()
        .find(|package| package.name.as_str() == "rgui-runtime")
        .expect("rgui-runtime package must exist");
    let direct = rgui_workspace_checks::normal_dependency_names(runtime);
    let expected: BTreeSet<String> = ["rgui-lang", "rgui-graphics-core"]
        .into_iter()
        .map(str::to_owned)
        .collect();
    assert_eq!(direct, expected);
}
```

在 `tools/rgui-workspace-checks/tests/dependency_policy.rs` 中：

1. 在 `components_never_depend_on_render_backends_or_applications` 的 `forbidden` 集合中加入 `"rgui-runtime"`，同时继续对组件直接依赖与运行期闭包执行断言。
2. 增加 workspace 内部依赖图无环测试：

```rust
fn workspace_package_by_name<'a>(metadata: &'a Metadata, name: &str) -> &'a Package {
    metadata
        .packages
        .iter()
        .find(|package| {
            metadata.workspace_members.contains(&package.id)
                && package.name.as_str() == name
        })
        .unwrap_or_else(|| panic!("missing workspace package: {name}"))
}

#[test]
fn workspace_internal_dependency_graph_is_acyclic() {
    let metadata = workspace_metadata();
    let packages: Vec<&Package> = metadata
        .packages
        .iter()
        .filter(|package| metadata.workspace_members.contains(&package.id))
        .collect();
    let names: BTreeSet<String> = packages.iter().map(|package| package.name.clone()).collect();
    let graph = component_graph(&packages, &names);

    let mut visiting = BTreeSet::new();
    let mut visited = BTreeSet::new();
    for name in &names {
        assert_acyclic(name, &graph, &mut visiting, &mut visited);
    }

    assert_eq!(
        graph
            .get("rgui-runtime")
            .expect("rgui-runtime must be in workspace graph"),
        &name_set(&["rgui-lang", "rgui-graphics-core"])
    );
    assert!(
        graph
            .get("rgui-vertical-slice")
            .expect("rgui-vertical-slice must be in workspace graph")
            .contains("rgui-runtime")
    );
    let runtime = workspace_package_by_name(&metadata, "rgui-runtime");
    let runtime_direct = normal_dependency_names(runtime);
    assert_eq!(runtime_direct, name_set(&["rgui-lang", "rgui-graphics-core"]));
}
```

运行：

```bash
cargo test -p rgui-workspace-checks
```

Expected: 依赖策略与运行期依赖审计全部通过；若因未更新根 `Cargo.toml` 或应用依赖而失败，应修正清单而不是削弱断言。

### Step 2：新增交互运行时文档

创建 `docs/interaction-runtime.md`，至少包含以下完整章节：

1. **定位与边界**：说明 `rgui-runtime` 是无窗口、后端口无关的交互基础层，直接依赖仅 `rgui-lang` 与 `rgui-graphics-core`，不替代平台事件循环、调度器、无障碍层或完整控件系统。
2. **公开 API**：列出 `InputEvent`、`Key`、`Modifiers`、`InteractionRuntime<M>`、`VerticalSliceSession` 的构造、同步、派发、布局查询与焦点查询签名。
3. **输入与坐标**：说明逻辑视口坐标、非有限值无效、有效 `PointerMove` 无副作用、`Tab`/`Enter`/`Space` 与 `Shift` 语义。
4. **同步与修订**：说明 `new`/`sync` 都由同一视图、样式、视口计算 `LayoutTree`，`sync` 清除未完成按下、递增修订且不产生消息；跨修订不点击。
5. **点击状态机与冒泡**：用步骤说明按下命中、未命中清空、新按下替换、释放取走、同修订同节点判定；说明 `LayoutTree::hit_test` 是唯一几何入口；说明目标到根与节点内声明顺序、不过滤非 `click`、不停止传播。
6. **焦点模型与复核**：说明先序可见 `Button` 候选、正反向回绕、无焦点选首/尾、点击转移最近可见按钮、`source_path + source_id` 复核与不自动转移。
7. **键盘激活**：说明 `KeyDown(Enter/Space)` 从焦点按钮执行 `click` 冒泡，不改变焦点或按下次态，`KeyUp` 不重复，`Shift` 不影响激活。
8. **确定性重放**：说明相同初始视图、样式、视口、同步边界和输入序列产生相同消息、焦点与布局，不依赖时钟、随机数或无序容器。
9. **垂直切片示例**：给出创建 `VerticalSliceSession`、查找当前可见按钮边框盒中心、派发按下/释放、处理返回 `CounterCardEvent` 并读取 `display_list` 的 Rust 示例。
10. **本轮非目标**：逐项列出原生窗口、平台事件循环、IME、剪贴板、拖放、系统对话框、pointer capture、hover/enter/leave、disabled、右键/双击/多点触控、异步任务、取消、定时器、动画、失效传播、帧调度、无障碍语义树、运行期解析器、布局变更与增量布局均未实现。

### Step 3：更新架构与蓝图

更新 `docs/architecture.md`：

- 在 workspace 分层图中加入 `rgui-runtime`，标明其依赖 `rgui-lang` 与 `rgui-graphics-core`，位于组件/应用与布局真值之间。
- 增加交互数据流说明：`ViewNode + StyleSheet + RenderTarget → compute_layout → LayoutTree → InteractionRuntime → Vec<M> → 应用 reducer → 新 ViewNode → sync`。
- 明确组件不依赖运行时、运行时无全局可变状态、既有 CPU/GPU 与宏层边界不变。

更新 `docs/framework-blueprint.md`：

- 第 6.1 节按实际验证结果更新成熟度，仅把“规范化输入模型、点击判定、事件冒泡、可见按钮焦点、Enter/Space 激活、确定性重放、垂直切片闭环”标为已覆盖，不把交互运行时整体标为完成。
- 第 6.8 节列出本轮已落地的数据流与仍缺失的平台事件循环、输入设备抽象、pointer capture、hover/disabled、快捷键系统、异步任务、定时器、动画、失效传播、帧调度、无障碍与平台适配。
- 更新版本记录，写明本轮证据路径与验证结果待 Task 7 实际执行后回写，不写入未运行的数字。

### Step 4：检查点

- [x] `rgui-runtime` 被纳入运行期依赖审计，闭包不含禁用引擎、后端、组件或应用。
- [x] 组件直接与传递依赖均不包含 `rgui-runtime`。
- [x] workspace 内部依赖图无环，运行时直接依赖恰为 `rgui-lang` 与 `rgui-graphics-core`。
- [x] 三份文档准确区分已实现基础与未实现完整运行时，不含超出证据的完成声明。

## Task 7：ECC 审查、全量验证、一致性审计与交付门禁

**Files:**

- Modify: `docs/verification.md`
- Create: `docs/superpowers/reviews/2026-12-29-headless-interaction-runtime-review.md`
- Modify: `docs/superpowers/plans/2026-12-29-headless-interaction-runtime-foundation.md`
- Modify: `openspec/changes/headless-interaction-runtime-foundation/tasks.md`
- Create: `docs/superpowers/reviews/2026-12-29-headless-interaction-runtime-consistency.md`

### Step 1：执行 ECC Rust 与安全审查

在完成实现文件后加载并应用：

- `/Users/chenchao/.codex/plugins/cache/ecc/ecc/2.2.3/skills/rust-patterns/SKILL.md`
- `/Users/chenchao/.codex/plugins/cache/ecc/ecc/2.2.3/skills/rust-testing/SKILL.md`
- `/Users/chenchao/.codex/plugins/cache/ecc/ecc/2.2.3/skills/security-review/SKILL.md`

审查 `Cargo.toml`、`rgui-runtime/**`、`apps/rgui-vertical-slice/**`、`tools/rgui-workspace-checks/tests/**` 与相关文档，至少检查：

- `rgui-runtime` 是否存在不必要约束、重复分配、重复样式解析或依赖泄漏；
- `PointerPress`/`PointerRelease`/`PointerMove` 在非有限坐标、未按下、错位、重复释放、跨 `sync` 下是否严格符合规格；
- `hit_test` 是否为唯一命中入口，是否绕过可见性、裁剪、半开边界或层叠顺序；
- 冒泡是否始终目标优先、同节点保持原始顺序、忽略非 `click`、不停止传播；
- `sync` 是否同时更新视图与布局、清除按下、按 `source_path + source_id` 复核焦点且不自动转移；
- `Tab`/`Shift+Tab` 遍历顺序、回绕、空候选、单候选、不可见按钮排除是否正确；
- `Enter`/`Space` 是否仅在 `KeyDown` 激活有效可见按钮、保持焦点与按下次态、`KeyUp` 不重复；
- 是否存在 `unsafe`、隐藏全局状态、非确定性迭代、动态引擎、JIT、tracing GC、反向依赖或环；
- 注释、文档、蓝图是否把本轮局部能力误写为完整 GUI 运行时。

将审查范围、发现、修复、复跑结果与 `open findings = 0` 写入 `docs/superpowers/reviews/2026-12-29-headless-interaction-runtime-review.md`。若发现未关闭，先修复并重跑全部相关验证，不得记录完成门禁。

### Step 2：执行全量质量门禁

按顺序运行并记录真实退出码与摘要：

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo test --workspace --all-features
cargo run -p rgui-vertical-slice -- --backend both
openspec validate headless-interaction-runtime-foundation --strict --no-interactive
git diff --check
```

Expected: 所有适用于当前环境的命令退出码为 `0`；`cargo test` 零失败；`openspec validate` 返回有效结果；`git diff --check` 无空白错误。若 `trybuild`、依赖下载或 GPU 出现环境限制，保留原始失败/限制输出，不修改断言掩盖问题；需要时按 `docs/verification.md` 已有 rsproxy 配置重跑，并同时记录原始失败与重跑结果。

### Step 3：回写验证记录

在 `docs/verification.md` 末尾追加“无窗口交互运行时基础迭代验证”章节，写入：

- 验证日期、Route、变更范围与未提交/未推送状态；
- 上面每条命令的实际退出码、通过/失败摘要与测试数量；
- 新增运行时与垂直切片测试覆盖矩阵；
- CPU/GPU 垂直切片实际输出；若 GPU 不可用，记录原始可用性原因；
- `openspec validate` 实际结果；
- `rgui-runtime` 依赖审计、组件不依赖运行时与 workspace 无环结论；
- 未执行 `git commit`、`git push`、OpenSpec 归档与交付审批的边界说明。

### Step 4：登记证据并检查门禁

按 Delivery Conductor 规定，只记录真实证据，不手改 `.codex/delivery-state.json`，不模拟批准：

```bash
python3 /Users/chenchao/.codex/plugins/cache/delivery-conductor/delivery-conductor/0.5.2/scripts/record.py --kind review --data '{
  "reviewer": "ecc",
  "findings_resolved": true,
  "security_checked": true,
  "a11y_checked": true,
  "open_findings": 0,
  "report": "docs/superpowers/reviews/2026-12-29-headless-interaction-runtime-review.md"
}'
```

对每条实际执行的验证命令分别记录 `command` 证据，包含真实 `command`、`result` 与 `exit_code`。随后运行：

```bash
python3 /Users/chenchao/.codex/plugins/cache/delivery-conductor/delivery-conductor/0.5.2/scripts/gate.py --advance
```

Expected: 顺序通过 `reviewed` 与 `verified`；任何门禁失败都必须停在原阶段并修复，不得跳到后续阶段。

### Step 5：更新任务、计划与一致性审计

仅在 Step 1 至 Step 4 全部通过后：

1. 把 `openspec/changes/headless-interaction-runtime-foundation/tasks.md` 中实际完成的 22 个条目改为 `[x]`。
2. 把本计划所有已完成步骤改为 `[x]`，将头部执行状态改为 `> **执行状态：已完成，等待交付确认。**`；在交付批准前不得写“已完成并归档”。
3. 创建 `docs/superpowers/reviews/2026-12-29-headless-interaction-runtime-consistency.md`，记录计划/任务勾选核对、审查报告存在、验证证据、文档声明与实际结果一致性、`open findings = 0`，并声明尚未提交、推送或归档。
4. 记录一致性审计并推进门禁：

```bash
python3 /Users/chenchao/.codex/plugins/cache/delivery-conductor/delivery-conductor/0.5.2/scripts/record.py --kind consistency_audit --data '{
  "report": "docs/superpowers/reviews/2026-12-29-headless-interaction-runtime-consistency.md",
  "findings_resolved": true,
  "open_findings": 0,
  "checks": []
}'
python3 /Users/chenchao/.codex/plugins/cache/delivery-conductor/delivery-conductor/0.5.2/scripts/gate.py --advance
```

Expected: `consistency_verified` 通过，阶段进入等待最终交付批准的 `CONSISTENCY_VERIFIED`，不得自动越过交付门禁。

### Step 6：请求交付批准并停止

创建交付审批请求：

```bash
python3 /Users/chenchao/.codex/plugins/cache/delivery-conductor/delivery-conductor/0.5.2/scripts/approve.py --gate delivery_approved --request
```

向用户展示完整交付摘要、变更文件、验证证据、审查与一致性结论、剩余风险以及精确的 `批准 <token>` 行，然后停止等待用户下一轮发送精确批准文本。不得自行批准、提交、推送、发布或归档。

### Step 7：交付批准后的归档与状态收尾

仅在用户发送精确交付批准文本并由可信 Hook 记录 `delivery_approved` 后：

1. 运行 `gate.py --advance` 确认交付门禁已通过。
2. 按 OpenSpec 流程同步/归档 `headless-interaction-runtime-foundation`，保留已批准规格内容与归档证据。
3. 把任务与计划状态更新为完成并归档，避免在归档前写“已归档”。
4. 记录归档证据并复核归档后的证据一致性：

```bash
python3 /Users/chenchao/.codex/plugins/cache/delivery-conductor/delivery-conductor/0.5.2/scripts/record.py --kind archive --data '{
  "tasks_updated": true,
  "openspec_archived": true
}'
python3 /Users/chenchao/.codex/plugins/cache/delivery-conductor/delivery-conductor/0.5.2/scripts/verify_evidence.py --state .codex/delivery-state.json
python3 /Users/chenchao/.codex/plugins/cache/delivery-conductor/delivery-conductor/0.5.2/scripts/host_trust.py
```

`git commit`、`git push`、创建分支与发布只在用户另行明确要求时执行。

### Step 8：检查点

- [x] ECC Rust 与安全审查报告已完成且 `open findings = 0`。
- [x] 格式、Clippy、全量测试、垂直切片 CPU/GPU、OpenSpec 校验与 diff 检查均记录真实结果。
- [x] 验证文档、蓝图、架构与运行时文档和实际证据一致。
- [x] 交付前一致性审计零发现，交付批准请求已创建并展示。
- [x] 未在 `delivery_approved` 前归档、提交、推送或发布。

## Self-Review

**1. 规格覆盖检查**

- 独立 `rgui-runtime` crate 与依赖边界：Task 1、Task 6。
- 规范输入、非有限值、有效移动无副作用、Shift 修饰：Task 1、Task 2、Task 4。
- 同一视图/样式/视口同步布局、修订号、跨同步清除按下：Task 2、Task 4。
- 仅通过 `LayoutTree::hit_test` 命中、按下/释放状态机、新按下替换、错位/无命中/先释放不点击：Task 2。
- 目标到根冒泡、节点内原始绑定顺序、忽略非 `click`、无停止传播：Task 2。
- 仅可见 `Button` 焦点、先序、正向/反向回绕、无焦点首尾、单候选、无候选、不可见排除：Task 3。
- 点击转移最近可见按钮、非按钮路径保持焦点：Task 3。
- `sync` 按 `source_path + source_id` 复核，失效清除且不自动转移：Task 3。
- `KeyDown(Enter/Space)` 激活与冒泡、`KeyUp` 不重复、Shift 不影响激活、无焦点不激活：Task 3。
- 确定性重放与失败路径不 panic：Task 4。
- 垂直切片会话、真实几何、状态更新、显示列表、旧接口兼容：Task 5。
- 依赖审计、无环 DAG、禁用引擎、文档与蓝图证据：Task 6、Task 7。
- ECC 审查、全量验证、一致性审计、交付与归档门禁：Task 7。

**2. 占位符检查**

计划中的每个代码步骤都给出具体文件路径、测试代码或实现片段；没有待补实现、泛化“处理边界情况”或依赖前文省略代码的占位步骤。验证章节要求填写的是运行后真实退出码与结果，不预填虚假通过数字。

**3. 类型一致性检查**

- `InputEvent`、`Key`、`Modifiers` 的字段与测试构造保持一致。
- `InteractionRuntime<M>` 的 `new`/`sync`/`dispatch`/`layout`/`focused_node` 签名在 Task 2、Task 3、Task 5 间一致。
- `FocusSnapshot` 与 `PressedNode` 为私有实现细节，公开 API 只暴露 `LayoutTree` 与 `LayoutNodeId`。
- `VerticalSliceSession` 通过应用现有 `CounterCardState`、`CounterCardEvent`、`update`、`view`、`styles`、`display_list` 组合，不引入新 reducer 或组件依赖。
- 测试辅助统一使用 `support::TestEvent`、`VIEWPORT`、`press`、`release` 与输入辅助函数，Task 2 至 Task 4 引用名称一致。

**4. 约束与风险复核**

- 计划没有把运行期交互基础描述为完整 GUI 运行时。
- 计划不引入 pointer capture、hover、disabled、快捷键、异步调度、动画、无障碍或平台依赖。
- 计划明确区分 `new`/`sync`/只读查询与需要 `M: Clone` 的 `dispatch`，避免给构造和查询添加不必要约束。
- 计划保留 rollout 回滚边界：新增 crate 与新增会话可独立移除，既有 `VerticalSlice`、布局、组件与渲染签名不变。
