use anyhow::Result;
use gpui::{App, AppContext, Application, WindowBounds, WindowOptions, point, px, size};
use meow_core::Buffer;
use meow_engine::{config::resolve_config, workspace::Workspace};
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
    workspace.read_git_branch();

    // Layered config (defaults < global < workspace) so an explicit
    // `[font]` section wins over the built-in defaults at startup.
    let config = resolve_config(&root);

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
            // Default theme is Meow Midnight (first built-in preset); the
            // Theme Picker / `:theme` can switch at runtime. A user-configured
            // `config.font_family` (if installed) wins over the built-in
            // priority list.
            let mut theme = Theme::from_def(&meow_core::theme::all_presets()[0]);
            theme.code_font = Theme::detect_code_font(
                &available_fonts,
                config.font.as_ref().and_then(|f| f.font_family.as_deref()),
            );
            theme.ui_font = Theme::detect_ui_font(
                &available_fonts,
                config
                    .font
                    .as_ref()
                    .and_then(|f| f.ui_font_family.as_deref()),
            );

            let open_result = cx.open_window(
                WindowOptions {
                    app_id: Some("meow".to_string()),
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
                move |window, cx| cx.new(|cx| EditorView::new(workspace, theme, window, cx)),
            );

            if open_result.is_err() {
                eprintln!("failed to open window");
                cx.quit();
            }

            cx.activate(true);
        });

    Ok(())
}
