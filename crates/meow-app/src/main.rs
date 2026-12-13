use anyhow::Result;
use gpui::{App, AppContext, Application, WindowBounds, WindowOptions, point, px, size};
use meow_engine::{Engine, NvimProcess};
use meow_ui::view::EditorView;

fn main() -> Result<()> {
    let args: Vec<String> = std::env::args().collect();
    let file_args: Vec<String> = args[1..].to_vec();

    let (engine_handle, receiver, ends) = meow_core::engine_channel();

    let mut process =
        NvimProcess::spawn(&file_args).map_err(|e| anyhow::anyhow!("failed to spawn nvim: {e}"))?;

    let stdin = process
        .take_stdin()
        .ok_or_else(|| anyhow::anyhow!("failed to get nvim stdin"))?;
    let stdout = process
        .take_stdout()
        .ok_or_else(|| anyhow::anyhow!("failed to get nvim stdout"))?;
    let child = process
        .child
        .take()
        .ok_or_else(|| anyhow::anyhow!("failed to get nvim child"))?;

    let _engine = Engine::start(stdin, stdout, child, ends.action_rx, ends.batch_tx)?;

    Application::new().run(move |cx: &mut App| {
        let engine_handle = engine_handle.clone();
        let receiver = receiver;

        let open_result = cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(gpui::Bounds::new(
                    point(px(100.0), px(100.0)),
                    size(px(1200.0), px(800.0)),
                ))),
                titlebar: Some(gpui::TitlebarOptions {
                    title: Some(gpui::SharedString::new_static("meow")),
                    appears_transparent: false,
                    traffic_light_position: None,
                }),
                ..Default::default()
            },
            move |_window, cx| cx.new(|cx| EditorView::new(engine_handle, receiver, cx)),
        );

        if open_result.is_err() {
            eprintln!("failed to open window");
            cx.quit();
        }

        cx.activate(true);
    });

    Ok(())
}
