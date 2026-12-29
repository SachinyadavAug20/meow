use anyhow::Result;
use gpui::{App, AppContext, Application, WindowBounds, WindowOptions, point, px, size};
use meow_core::{Buffer, Position};
use meow_engine::{config::resolve_config, workspace::Workspace};
use meow_ui::{icons::MeowAssets, theme::Theme, view::EditorView};

mod cli;
use cli::CliAction;

fn main() -> Result<()> {
    let args: Vec<String> = std::env::args().collect();

    // --- Zero-dep CLI parsing: --version, --help, file:line:col -----------
    let cli_action = cli::parse_cli_args(args[1..].to_vec());

    // Handle --version / --help immediately, before GPUI initialization.
    match &cli_action {
        CliAction::Version => {
            CliAction::Version.print_version();
            return Ok(());
        }
        CliAction::Help => {
            CliAction::Help.print_help();
            return Ok(());
        }
        CliAction::Open { .. } => {}
    }

    let CliAction::Open {
        workspace: cli_workspace,
        files: cli_files,
    } = cli_action
    else {
        unreachable!("help/version handled above")
    };

    // Resolve the canonical workspace root from the CLI workspace or first file.
    let first_path = cli_files.first().map(|ft| ft.path.as_path());
    let cli_path = cli_workspace.as_deref().or(first_path);
    let root = Workspace::resolve_workspace_root_unbounded(cli_path);
    let mut workspace = Workspace::new();
    workspace.root_dir = Some(root.clone());
    workspace.build_file_tree();
    workspace.read_git_branch();

    // Layered config (defaults < global < workspace).
    let config = resolve_config(&root);

    // Open the file(s) from CLI args (if any).
    let mut first_file_opened = false;
    for ft in &cli_files {
        let path = &ft.path;
        if path.is_file() {
            let (line, col) = match (ft.line, ft.col) {
                (Some(line), col_opt) => {
                    // Convert 1-based line from CLI to 0-based; col defaults to 0.
                    let line0 = line.saturating_sub(1);
                    let col0 = col_opt.map_or(0, |c| c.saturating_sub(1));
                    workspace.open_file_replacing_scratch(path);
                    if let Some(buf) = workspace.active_buffer_mut() {
                        buf.set_cursor_position(Position {
                            line: line0,
                            col: col0,
                        });
                    }
                    workspace.scroll_top = 0;
                    (line0, col0)
                }
                _ => {
                    workspace.open_file_replacing_scratch(path);
                    (0, 0)
                }
            };
            let _ = (line, col);
            first_file_opened = true;
        }
    }

    // Home Screen: when launching with no file args (meow or meow .),
    // show the Home Screen instead of an empty scratch tab.
    if cli_files.is_empty()
        || (cli_files.len() == 1 && std::path::Path::new(&cli_files[0].path).is_dir())
    {
        workspace.home_screen = true;
    } else if !first_file_opened {
        // Always start with at least one (scratch) buffer so the view never
        // panics on "no active buffer".
        if workspace.buffers.is_empty() {
            workspace.buffers.push(Buffer::empty());
        }
    }

    // Restore the saved session only when no file argument was passed and
    // MEOW_QA_ACTION is unset (kept deterministic for Visual QA).
    let should_restore_session = cli_files.is_empty() && std::env::var("MEOW_QA_ACTION").is_err();

    Application::new()
        .with_assets(MeowAssets)
        .run(move |cx: &mut App| {
            // Detect the best available coding font and apply it to the theme.
            let available_fonts = cx.text_system().all_font_names();
            // Default to the corporate dark theme; fall back to the first
            // preset if it is somehow missing.
            let presets = meow_core::theme::all_presets();
            let default_def = presets
                .iter()
                .find(|t| t.id == "meow-corporate-dark")
                .cloned()
                .unwrap_or_else(|| presets[0].clone());
            let mut theme = Theme::from_def(&default_def);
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

            let app_id = std::env::var("MEOW_QA_APP_ID").unwrap_or_else(|_| "meow".to_string());
            let open_result = cx.open_window(
                WindowOptions {
                    app_id: Some(app_id),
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
                move |window, cx| {
                    cx.new(|cx| {
                        EditorView::new(workspace, theme, window, cx, should_restore_session)
                    })
                },
            );

            if open_result.is_err() {
                eprintln!("failed to open window");
                cx.quit();
            }

            if std::env::var_os("MEOW_QA_APP_ID").is_none() {
                cx.activate(true);
            }
        });

    Ok(())
}
