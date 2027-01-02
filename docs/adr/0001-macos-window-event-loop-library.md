# ADR 0001: macOS Window and Event Loop Library

- Status: Accepted
- Date: 2027-01-02
- Scope: P1/M1 `M1-D1` single-window lifecycle and macOS adaptation
- Decision owner: RUST-GUI workspace

## Context

`M1-D1` needs a real, ordinary, resizable macOS window, a main-thread event loop,
physical/logical size and backing-scale observation, a native close path, and a
bounded shutdown with deterministic resource accounting. The workspace forbids
`unsafe` in every crate (`unsafe_code = "deny"`), targets Rust 1.85, and keeps
platform-specific dependencies outside the language, runtime, component, and
graphics layers.

The project-specific part is the lifecycle state machine, structured errors,
resource handles and ledger, normalized metrics/events, and deterministic test
adapter. No independent crate provides that contract. Native window creation and
event pumping are mature-library territory and will not be reimplemented.

## Candidate Evaluation

Metadata was queried on 2027-01-02 from crates.io, the local Cargo sparse index,
the GitHub API, and `cargo info`/local registry source. Values below are the
observed values rather than estimates.

| Candidate | Version | License | MSRV | Total / recent downloads | Repository activity | Fit and decision |
|---|---:|---|---:|---:|---|---|
| `objc2-app-kit` | `0.3.2` (released 2025-10-04) | `Zlib OR Apache-2.0 OR MIT` | 1.71 | 128,315,613 / 63,329,794 | `madsmtm/objc2`, 1,126 stars, pushed 2026-12-10 | Safe Rust bindings over AppKit with safe `NSApplication`/`NSWindow` methods; target-only, no cross-platform window model. **Selected.** |
| `winit` | `0.30.13` (released 2026-03-02) | `Apache-2.0` | 1.70.0 | 81,841,591 / 25,818,108 | `rust-windowing/winit`, 6,371 stars, pushed 2027-01-01 | Active and popular, but introduces a broad cross-platform application/event-loop abstraction and its own platform dependency graph. Rejected for this deliberately single-platform lifecycle adapter. |
| `tao` | `0.36.0` (released 2026-07-29) | `Apache-2.0` | 1.74 | 65,506,065 / 29,161,176 | `tauri-apps/tao`, 2,261 stars, pushed 2026-12-30 | Active cross-platform window abstraction, but heavier than the required single macOS window and event-pump surface. Rejected. |
| Hand-written Objective-C/AppKit FFI | n/a | project-owned | n/a | n/a | n/a | Would add a new direct FFI/`unsafe` maintenance boundary solely to wrap APIs already exposed safely by a maintained library. Rejected. |

`winit 0.31.0-beta.3` requires Rust 1.86 and is pre-release; it is not compatible
with the workspace MSRV and is not selected. The `rgui` state machine, ledger,
metrics normalization, and scripted adapter are evaluated separately: they are
small, project-specific pure contracts without a mature standalone replacement
and therefore remain in the workspace-owned `rgui-window` crate.

## Dependency Closure Check

The selected closure is declared only under
`[target.'cfg(target_os = "macos")'.dependencies]` in
`platforms/rgui-platform-macos/Cargo.toml` and locked to exact versions:

- `objc2 = "=0.6.5"` — MIT, MSRV 1.71
- `objc2-app-kit = "=0.3.2"` — `Zlib OR Apache-2.0 OR MIT`, MSRV 1.71
- `objc2-foundation = "=0.3.2"` — MIT, MSRV 1.71
- `objc2-core-foundation = "=0.3.2"` (enabled by `objc2-app-kit`) —
  `Zlib OR Apache-2.0 OR MIT`, MSRV 1.71

All versions satisfy the workspace MSRV 1.85 and the reviewed permissive license
set. No direct Objective-C runtime or AppKit FFI is declared by any workspace
crate. The selected library owns its internal unsafe implementation; workspace
crates continue to inherit `unsafe_code = "deny"` without exceptions.

## Decision

1. Add a platform-neutral `rgui-window` crate containing the lifecycle state
   machine, structured errors, resource handles/ledger, metric snapshots,
   lifecycle events, adapter contract, session orchestration, and deterministic
   `ScriptedAdapter`.
2. Add `rgui-platform-macos` as the sole owner of AppKit bindings. It exposes no
   `objc2` or AppKit type in its public API and maps native observations to
   `rgui-window` values through pure translation functions.
3. Use `objc2-app-kit 0.3.2` through its safe Rust APIs: `MainThreadMarker`,
   `NSApplication`, `NSViewController`, `NSWindow`, `NSEvent`, and Foundation
   date/string/geometry types. The event pump is bounded by phase deadlines and
   `nextEventMatchingMask:untilDate:inMode:dequeue:`; it never calls the
   unbounded `NSApplication::run` loop.
4. Keep the public lifecycle contract free of native window handles, pointers,
   and input/text/render event types. GPU/CPU surfaces are explicit selections
   only; no rendering is added by this ADR.

## Public Contract Fixed by This ADR

```rust
pub enum LifecycleState { Starting, Running, CloseRequested, Stopping, Stopped, Failed }
pub enum BackendKind { Cpu, Gpu }
pub enum ResourceKind { EventLoop, Window, Surface, Backend }
pub struct ResourceHandle { /* session_id, kind, generation */ }
pub struct WindowConfig {
    pub title: String,
    pub initial_logical_size: rgui_window::LogicalSize,
    pub scale_factor: f64,
    pub backend: Option<rgui_window::BackendKind>,
}
```

The only accepted state edges are `Starting -> Running | CloseRequested |
Failed`, `Running -> CloseRequested | Failed`, `CloseRequested -> Stopping |
Failed`, and `Stopping -> Stopped | Failed`. `Stopped` and `Failed` are terminal.
Validation rejects non-positive/non-finite initial logical dimensions, invalid
scale factors, and a missing backend selection. Runtime physical zero is allowed
as a transient. Handles are `Copy + Eq + Ord`, carry session identity, kind, and
a monotonic per-kind generation, and are never reused within a session.

## Consequences and Boundaries

- The platform dependency graph stays isolated: only `rgui-platform-macos`
  depends on the AppKit bindings; `rgui-window` has no external dependency.
- `rgui-runtime` retains exactly `rgui-lang` and `rgui-graphics-core` as normal
  dependencies. Existing offscreen rendering and CLI behavior are unchanged.
- Native close is exercised through the public `NSWindow::performClose` path and
  normalized once into `CloseRequested`; the adapter does not implement an unsafe
  delegate or add raw AppKit FFI.
- No Windows/Linux, multi-window, multi-display, full-screen, menu, tray,
  clipboard, drag-and-drop, file-dialog, input, IME, text, image, or presentation
  capability is introduced.
- If the selected safe APIs prove insufficient for the required real-window
  smoke, implementation stops and a separate minimal-FFI ADR would be required;
  no exception is silently added here.
