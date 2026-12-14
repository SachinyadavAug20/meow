use anyhow::Result;
use gpui::{App, AppContext, Application, WindowBounds, WindowOptions, point, px, size};
use meow_core::Buffer;
use meow_engine::workspace::Workspace;
use meow_ui::{icons::MeowAssets, theme::Theme, view::EditorView};

fn main() -> Result<()> {
    let args: Vec<String> = std::env::args().collect();
    let file_args: Vec<String> = args[1..].to_vec();

    let mut workspace = Workspace::new();

    // Resolve the canonical workspace root from the first CLI arg (if any).
    let cli_path = file_args.first().map(std::path::Path::new);
    let root = Workspace::resolve_workspace_root(cli_path);
    workspace.root_dir = Some(root.clone());
    workspace.build_file_tree();

    // Distraction-free default: hide the sidebar when opening a single file;
    // show it when opening a directory or no args at all. `Ctrl+f` / `<Space>e`
    // toggles it instantly either way.
    let opened_file = file_args
        .first()
        .is_some_and(|f| std::path::Path::new(f).is_file());
    workspace.sidebar_open = !opened_file;

    // Open the file from CLI args (if any) after the root is established.
    if let Some(first_file) = file_args.first() {
        let path = std::path::Path::new(first_file);
        if path.is_file() {
            workspace.open_file_replacing_scratch(path);
        }
    }

    // Home Screen: when launching with no file args (meow or meow .),
    // show the Home Screen instead of an empty scratch tab.
    if file_args.is_empty()
        || (file_args.len() == 1 && std::path::Path::new(&file_args[0]).is_dir())
    {
        workspace.home_screen = true;
        // Don't push a scratch buffer; the Home Screen is shown instead.
    } else {
        // Always start with at least one (scratch) buffer so the view never
        // panics on "no active buffer".
        if workspace.buffers.is_empty() {
            workspace.buffers.push(Buffer::empty());
        }
    }

    Application::new()
        .with_assets(MeowAssets)
        .run(move |cx: &mut App| {
            // Detect the best available coding font and apply it to the theme.
            let available_fonts = cx.text_system().all_font_names();
            let mut theme = Theme::dark();
            theme.code_font = Theme::detect_code_font(&available_fonts);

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
                move |_window, cx| cx.new(|cx| EditorView::new(workspace, theme, cx)),
            );

            if open_result.is_err() {
                eprintln!("failed to open window");
                cx.quit();
            }

            cx.activate(true);
        });

    Ok(())
}
