use std::error::Error;
use std::path::Path;

use rgui_graphics_core::{Color, DisplayList, RenderBackend, RenderTarget};
use rgui_graphics_cpu::CpuRenderer;
use rgui_graphics_gpu::GpuRenderer;
use rgui_lang::{build_display_list, compute_layout, style, view, StyleSheet, ViewNode};
use rgui_vertical_slice::artifacts::write_png;

const DESKTOP: RenderTarget = RenderTarget::new(320, 200);
const MOBILE: RenderTarget = RenderTarget::new(720, 1280);

fn showcase_styles() -> StyleSheet {
    style! { "
        .stage {
            display: flex;
            flex-direction: column;
            gap: 8px;
            margin: 6px;
            padding: 10px;
            background-color: #0f172a;
        }
        .header {
            height: 20px;
            margin: 2px;
            background-color: #2563eb;
            border-radius: 4px;
        }
        .toolbar {
            display: flex;
            flex-direction: row;
            gap: 10px;
            height: 48px;
            padding: 8px;
            justify-content: space-between;
            align-items: center;
            background-color: #111827;
            border-radius: 6px;
        }
        .chip {
            flex-grow: 1;
            flex-basis: 0px;
            max-width: 96px;
            height: 28px;
            background-color: #38bdf8;
            border-radius: 4px;
        }
        .chip-accent {
            flex-grow: 2;
            flex-basis: 0px;
            min-width: 64px;
            max-width: 180px;
            height: 36px;
            background-color: #34d399;
            border-radius: 4px;
        }
        .chip-dot {
            width: 24px;
            height: 24px;
            background-color: #f472b6;
            border-radius: 12px;
        }
        .body {
            display: flex;
            flex-direction: row;
            flex-grow: 1;
            gap: 12px;
            min-height: 48px;
            padding: 12px;
            align-items: stretch;
            background-color: #111827;
            border-radius: 6px;
        }
        .pane {
            flex-grow: 1;
            flex-basis: 0px;
            min-width: 40px;
            background-color: #e5e7eb;
            border-radius: 6px;
        }
        .pane-fixed {
            flex-basis: 72px;
            flex-shrink: 1;
            min-width: 24px;
            background-color: #f59e0b;
            border-radius: 6px;
        }
        .pane-card {
            flex-grow: 1;
            flex-basis: 0px;
            max-width: 240px;
            margin: 8px;
            background-color: #7c3aed;
            border-radius: 6px;
        }
    " }
}

fn showcase_view() -> ViewNode<()> {
    view! {
        <Column class="stage">
            <Label class="header" label="Layout" />
            <Row class="toolbar">
                <Panel class="chip" />
                <Panel class="chip-accent" />
                <Panel class="chip-dot" />
            </Row>
            <Row class="body">
                <Panel class="pane" />
                <Panel class="pane-fixed" />
                <Panel class="pane-card" />
            </Row>
        </Column>
    }
}

fn display_list(target: RenderTarget) -> DisplayList {
    let mut list = build_display_list(&showcase_view(), &showcase_styles(), target);
    list.set_clear(Color::rgb(15, 23, 42));
    list
}

fn wrap_styles() -> StyleSheet {
    style! { "
        .wrap-stage {
            display: flex;
            flex-direction: column;
            gap: 8px;
            padding: 10px;
            background-color: #0f172a;
        }
        .wrap-header {
            height: 22px;
            margin: 2px;
            background-color: #2563eb;
            border-radius: 4px;
        }
        .tag-flow {
            display: flex;
            flex-direction: row;
            flex-grow: 1;
            flex-wrap: wrap;
            gap: 8px;
            padding: 8px;
            align-content: space-between;
            align-items: flex-start;
            background-color: #111827;
            border-radius: 6px;
        }
        .tag {
            height: 28px;
            flex-shrink: 1;
            border-radius: 6px;
        }
        .tag-a {
            width: 110px;
            order: 2;
            background-color: #38bdf8;
        }
        .tag-b {
            width: 125px;
            height: 36px;
            order: 0;
            background-color: #34d399;
        }
        .tag-c {
            width: 130px;
            order: 1;
            background-color: #f59e0b;
        }
        .tag-d {
            width: 140px;
            height: 24px;
            order: 0;
            align-self: center;
            background-color: #7c3aed;
        }
        .tag-e {
            width: 150px;
            order: -1;
            align-self: stretch;
            background-color: #f472b6;
        }
        .tag-f {
            width: 95px;
            height: 24px;
            order: 1;
            align-self: flex-end;
            background-color: #fb7185;
        }
    " }
}

fn wrap_view() -> ViewNode<()> {
    view! {
        <Column class="wrap-stage">
            <Label class="wrap-header" label="Flex wrap" />
            <Row class="tag-flow">
                <Panel id="wrap-tag-a" class="tag tag-a" />
                <Panel id="wrap-tag-b" class="tag tag-b" />
                <Panel id="wrap-tag-c" class="tag tag-c" />
                <Panel id="wrap-tag-d" class="tag tag-d" />
                <Panel id="wrap-tag-e" class="tag tag-e" />
                <Panel id="wrap-tag-f" class="tag tag-f" />
            </Row>
        </Column>
    }
}

fn wrap_display_list(target: RenderTarget) -> DisplayList {
    let mut list = build_display_list(&wrap_view(), &wrap_styles(), target);
    list.set_clear(Color::rgb(15, 23, 42));
    list
}

fn wrap_scene_wraps_to_later_line(target: RenderTarget) -> bool {
    let tree = compute_layout(&wrap_view(), &wrap_styles(), target);
    let first = tree
        .nodes()
        .iter()
        .find(|node| node.source_id.as_deref() == Some("wrap-tag-e"));
    let last = tree
        .nodes()
        .iter()
        .find(|node| node.source_id.as_deref() == Some("wrap-tag-a"));
    match (first, last) {
        (Some(first), Some(last)) => last.border_box.y > first.border_box.y + 1e-3,
        _ => false,
    }
}

fn box_model_styles() -> StyleSheet {
    style! { "
        .box-stage {
            display: flex;
            flex-direction: column;
            gap: 8px;
            padding: 10px;
            background-color: #0f172a;
        }
        .box-title {
            height: 10%;
            margin: 2px;
            background-color: #2563eb;
            border-radius: 4px;
        }
        .box-grid {
            display: flex;
            flex-direction: row;
            flex-grow: 1;
            flex-wrap: wrap;
            row-gap: 5%;
            column-gap: 4%;
            padding: 8px;
            align-content: flex-start;
            align-items: flex-start;
            background-color: #111827;
            border-radius: 6px;
        }
        .box-card {
            box-sizing: content-box;
            width: 40%;
            height: 20%;
            padding: 6px;
            border-radius: 5px;
        }
        .box-a {
            background-color: #38bdf8;
        }
        .box-b {
            background-color: #34d399;
        }
        .box-c {
            background-color: #f59e0b;
        }
    " }
}

fn box_model_view() -> ViewNode<()> {
    view! {
        <Column class="box-stage">
            <Label class="box-title" label="Box model" />
            <Row class="box-grid">
                <Panel id="box-a" class="box-card box-a" />
                <Panel id="box-b" class="box-card box-b" />
                <Panel id="box-c" class="box-card box-c" />
            </Row>
        </Column>
    }
}

fn box_model_display_list(target: RenderTarget) -> Result<DisplayList, Box<dyn Error>> {
    let tree = compute_layout(&box_model_view(), &box_model_styles(), target);
    let first = tree
        .nodes()
        .iter()
        .find(|node| node.source_id.as_deref() == Some("box-a"));
    let second = tree
        .nodes()
        .iter()
        .find(|node| node.source_id.as_deref() == Some("box-b"));
    let wrapped = tree
        .nodes()
        .iter()
        .find(|node| node.source_id.as_deref() == Some("box-c"));
    let (Some(first), Some(second), Some(wrapped)) = (first, second, wrapped) else {
        return Err("box-model scene is missing an expected card".into());
    };
    if second.border_box.x <= first.border_box.x + first.border_box.width + 1.0 {
        return Err("box-model cards did not preserve the column gap".into());
    }
    if wrapped.border_box.y <= first.border_box.y + first.border_box.height + 1.0 {
        return Err("box-model scene did not wrap a card onto a later line".into());
    }
    let mut list = tree.display_list();
    list.set_clear(Color::rgb(15, 23, 42));
    Ok(list)
}

fn render_viewport(
    prefix: &str,
    label: &str,
    list: &DisplayList,
    cpu: &mut CpuRenderer,
    gpu: &mut GpuRenderer,
) -> Result<(), Box<dyn Error>> {
    let cpu_frame = cpu.render(list)?;
    let cpu_path = format!("artifacts/renders/{prefix}-{label}-cpu.png");
    write_png(Path::new(&cpu_path), &cpu_frame)?;

    let gpu_frame = gpu.render(list)?;
    let gpu_path = format!("artifacts/renders/{prefix}-{label}-gpu.png");
    write_png(Path::new(&gpu_path), &gpu_frame)?;

    if cpu_frame.rgba8 != gpu_frame.rgba8 {
        return Err(format!("CPU and GPU frames differ for {label}").into());
    }
    Ok(())
}

fn main() -> Result<(), Box<dyn Error>> {
    let mut cpu = CpuRenderer::new();
    let mut gpu = GpuRenderer::new()?;
    let desktop_list = display_list(DESKTOP);
    render_viewport("layout", "desktop", &desktop_list, &mut cpu, &mut gpu)?;
    let mobile_list = display_list(MOBILE);
    render_viewport("layout", "mobile", &mobile_list, &mut cpu, &mut gpu)?;

    let wrap_desktop = wrap_display_list(DESKTOP);
    if !wrap_scene_wraps_to_later_line(DESKTOP) {
        return Err("desktop wrap scene did not wrap an item onto a later line".into());
    }
    render_viewport("layout-wrap", "desktop", &wrap_desktop, &mut cpu, &mut gpu)?;

    let wrap_mobile = wrap_display_list(MOBILE);
    if !wrap_scene_wraps_to_later_line(MOBILE) {
        return Err("mobile wrap scene did not wrap an item onto a later line".into());
    }
    render_viewport("layout-wrap", "mobile", &wrap_mobile, &mut cpu, &mut gpu)?;

    let box_desktop = box_model_display_list(DESKTOP)?;
    render_viewport("box-model", "desktop", &box_desktop, &mut cpu, &mut gpu)?;

    let box_mobile = box_model_display_list(MOBILE)?;
    render_viewport("box-model", "mobile", &box_mobile, &mut cpu, &mut gpu)?;
    Ok(())
}
