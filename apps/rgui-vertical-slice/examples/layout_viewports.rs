use std::error::Error;
use std::path::Path;

use rgui_graphics_core::{Color, DisplayList, RenderBackend, RenderTarget};
use rgui_graphics_cpu::CpuRenderer;
use rgui_graphics_gpu::GpuRenderer;
use rgui_lang::{build_display_list, style, view, StyleSheet, ViewNode};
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

fn render_viewport(
    label: &str,
    target: RenderTarget,
    cpu: &mut CpuRenderer,
    gpu: &mut GpuRenderer,
) -> Result<(), Box<dyn Error>> {
    let list = display_list(target);
    let cpu_frame = cpu.render(&list)?;
    let cpu_path = format!("artifacts/renders/layout-{label}-cpu.png");
    write_png(Path::new(&cpu_path), &cpu_frame)?;

    let gpu_frame = gpu.render(&list)?;
    let gpu_path = format!("artifacts/renders/layout-{label}-gpu.png");
    write_png(Path::new(&gpu_path), &gpu_frame)?;

    if cpu_frame.rgba8 != gpu_frame.rgba8 {
        return Err(format!("CPU and GPU frames differ for {label}").into());
    }
    Ok(())
}

fn main() -> Result<(), Box<dyn Error>> {
    let mut cpu = CpuRenderer::new();
    let mut gpu = GpuRenderer::new()?;
    render_viewport("desktop", DESKTOP, &mut cpu, &mut gpu)?;
    render_viewport("mobile", MOBILE, &mut cpu, &mut gpu)?;
    Ok(())
}
