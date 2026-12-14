use anyhow::Result;
use gpui::{App, AppContext, Application, WindowBounds, WindowOptions, point, px, size};
use meow_core::Buffer;
use meow_engine::workspace::Workspace;
use meow_ui::view::EditorView;

fn main() -> Result<()> {
    let args: Vec<String> = std::env::args().collect();
    let file_args: Vec<String> = args[1..].to_vec();

    let mut workspace = Workspace::new();

    // Open file from CLI args, or use current directory as workspace root
    if let Some(first_file) = file_args.first() {
        let path = std::path::Path::new(first_file);
        if path.is_dir() {
            workspace.root_dir = Some(path.to_path_buf());
            workspace.build_file_tree();
            workspace.sidebar_open = true;
        } else if let Some(parent) = path.parent() {
            workspace.root_dir = Some(parent.to_path_buf());
            workspace.build_file_tree();
            workspace.open_file(path);
        } else {
            workspace.open_file(path);
        }
    } else {
        // No args: open current directory with the sidebar visible.
        workspace.root_dir = Some(std::env::current_dir().unwrap_or_default());
        workspace.build_file_tree();
        workspace.sidebar_open = true;
    }

    // Always start with at least one (scratch) buffer so the view never
    // panics on "no active buffer".
    if workspace.buffers.is_empty() {
        workspace.buffers.push(Buffer::empty());
    }

    Application::new().run(move |cx: &mut App| {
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
            move |_window, cx| cx.new(|cx| EditorView::new(workspace, cx)),
        );

        if open_result.is_err() {
            eprintln!("failed to open window");
            cx.quit();
        }

        cx.activate(true);
    });

    Ok(())
}
