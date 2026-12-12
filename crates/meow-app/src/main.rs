use anyhow::Result;
use gpui::AppContext;
use meow_engine::{NvimEngine, NvimProcess, NvimRedrawReader};
use meow_ui::view::EditorView;
use std::path::Path;
use std::sync::Arc;
use std::sync::mpsc;
use std::thread;
use tokio::sync::Mutex as AsyncMutex;

fn main() -> Result<()> {
    let args: Vec<String> = std::env::args().collect();
    let _file = args.get(1).map(Path::new);

    gpui::Application::new().run(|cx: &mut gpui::App| {
        // Spawn nvim process inside the Tokio runtime
        let mut process = match NvimProcess::spawn(&[]) {
            Ok(p) => p,
            Err(e) => {
                eprintln!("failed to spawn nvim: {e}");
                return;
            }
        };
        let stdin = match process.take_stdin() {
            Some(s) => s,
            None => {
                eprintln!("failed to get nvim stdin");
                return;
            }
        };
        let stdout = match process.take_stdout() {
            Some(s) => s,
            None => {
                eprintln!("failed to get nvim stdout");
                return;
            }
        };

        // Create redraw channel
        let (tx, rx) = mpsc::channel();

        // Create engine with stdin + receiver
        let engine = NvimEngine::new(stdin, rx);
        let engine =
            Arc::new(AsyncMutex::new(Box::new(engine)
                as Box<
                    dyn meow_core::EditorEngine<Error = meow_core::CoreError>,
                >));

        // Clone engine for spawn tasks
        let engine_for_attach = engine.clone();

        // Create redraw reader (takes ChildStdout directly)
        let reader = NvimRedrawReader::new(stdout, tx);

        // Spawn the redraw reader task on a std thread (blocking I/O)
        thread::spawn(move || {
            reader.run();
        });

        let _ = cx.open_window(gpui::WindowOptions::default(), |window, cx| {
            // Attach nvim to window
            let engine = engine_for_attach.clone();
            let engine_for_spawn = engine.clone();
            cx.spawn(async move |_cx| {
                let mut engine = engine_for_spawn.lock().await;
                let _ = engine.attach(80, 24).await;
            })
            .detach();

            // Create editor view entity
            let engine_for_view = engine.clone();
            cx.new(|cx| EditorView::new(window, cx, engine_for_view))
        });
    });

    Ok(())
}
