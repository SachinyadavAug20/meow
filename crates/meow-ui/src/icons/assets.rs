use gpui::AssetSource;
use std::path::Path;

use crate::icons::{
    svg_code::{
        ASM_SVG, C_H_DOT_SVG, C_SVG, CPP_SVG, CS_SVG, DART_SVG, ELIXIR_SVG, ELM_SVG, ERLANG_SVG,
        FS_SVG, GO_SVG, HS_SVG, IPYNB_SVG, JAVA_SVG, JL_SVG, KOTLIN_SVG, LUA_SVG, MATLAB_SVG,
        ML_SVG, NIM_SVG, OBJC_SVG, ODIN_SVG, PERL_SVG, PHP_SVG, PYTHON_SVG, R_SVG, RUBY_SVG,
        RUST_SVG, SCALA_SVG, SOLIDITY_SVG, SWIFT_SVG, V_SVG, WASM_SVG, ZIG_SVG,
    },
    svg_files_ops::{
        ARCHIVE_SVG, AUDIO_SVG, BINARY_SVG, BUILD_SVG, CHANGELOG_SVG, CI_SVG, DOCKER_SVG, FONT_SVG,
        GIT_SVG, IMAGE_SVG, KEY_SVG, LICENSE_SVG, MARKDOWN_SVG, NIX_SVG, PDF_SVG, RST_SVG,
        SHELL_SVG, SVG_FILE_SVG, TERRAFORM_SVG, TEX_SVG, TXT_SVG, VIDEO_SVG,
    },
    svg_web_data::{
        ASTRO_SVG, CARGO_TOML_SVG, CSS_SVG, CSV_SVG, ENV_SVG, GRAPHQL_SVG, HTML_SVG, INI_SVG,
        JS_SVG, JSON_SVG, JSX_SVG, LOCK_SVG, PRISMA_SVG, PROTO_SVG, SCSS_SVG, SQL_SVG, SQLITE_SVG,
        SVELTE_SVG, TAILWIND_SVG, TOML_SVG, TS_DOT_DTS_SVG, TS_SVG, TSX_SVG, VUE_SVG, XML_SVG,
        YAML_SVG,
    },
};

/// The application's asset source, providing inline SVG icons and filesystem
/// image loading.
///
/// Inline icons are embedded as strings (color-tintable via `currentColor`).
/// Filesystem image paths (PNG/JPEG/SVG/etc.) are loaded from disk: SVGs are
/// rasterized to PNG via `resvg`/`tiny-skia` so `gpui::img()` can render them.
#[derive(Default)]
pub struct MeowAssets;

impl AssetSource for MeowAssets {
    fn load(&self, path: &str) -> gpui::Result<Option<std::borrow::Cow<'static, [u8]>>> {
        // Inline icons first (chrome + cat logo + every file/folder icon).
        if let Some(svg) = inline_icon(path) {
            return Ok(Some(std::borrow::Cow::Owned(svg.into_bytes())));
        }

        // Filesystem images: raster images are returned as-is; SVGs are
        // rasterized to PNG so gpui::img() can decode them.
        let p = Path::new(path);
        if p.is_file() {
            let ext = p
                .extension()
                .and_then(|e| e.to_str())
                .unwrap_or("")
                .to_lowercase();
            match ext.as_str() {
                "svg" => {
                    if let Some(png) = rasterize_svg_to_png(p) {
                        return Ok(Some(std::borrow::Cow::Owned(png)));
                    }
                }
                "png" | "jpg" | "jpeg" | "webp" | "gif" | "bmp" | "ico" | "tiff" | "avif" => {
                    if let Ok(bytes) = std::fs::read(p) {
                        return Ok(Some(std::borrow::Cow::Owned(bytes)));
                    }
                }
                _ => {}
            }
        }

        Ok(None)
    }

    fn list(&self, _path: &str) -> gpui::Result<Vec<gpui::SharedString>> {
        Ok(vec![])
    }
}

/// Inline SVG icon lookup by asset path. Covers every chrome, file and folder
/// icon path key used by `render_file_icon` / `render_folder_icon`.
fn inline_icon(path: &str) -> Option<String> {
    match path {
        // ---- Chrome / UI icons ----
        "icons/chevron_right.svg" => Some(super::chrome_svg::CHEVRON_RIGHT_SVG.to_string()),
        "icons/chevron_down.svg" => Some(super::chrome_svg::CHEVRON_DOWN_SVG.to_string()),
        "icons/chevron_up.svg" => Some(super::chrome_svg::CHEVRON_UP_SVG.to_string()),
        "icons/close.svg" => Some(super::chrome_svg::CLOSE_SVG.to_string()),
        "icons/outline.svg" => Some(super::chrome_svg::OUTLINE_SVG.to_string()),
        "icons/search.svg" => Some(super::chrome_svg::SEARCH_SVG.to_string()),
        "icons/file_search.svg" => Some(super::chrome_svg::FILE_SEARCH_SVG.to_string()),
        "icons/plus.svg" => Some(super::chrome_svg::PLUS_SVG.to_string()),
        "icons/cat_logo.svg" => Some(super::chrome_svg::CAT_LOGO_SVG.to_string()),
        "icons/cat_logo_light.svg" => Some(super::chrome_svg::CAT_LOGO_LIGHT_SVG.to_string()),
        "icons/code.svg" => Some(super::chrome_svg::CODE_SVG.to_string()),
        "icons/book_open.svg" => Some(super::chrome_svg::BOOK_OPEN_SVG.to_string()),
        "icons/power.svg" => Some(super::chrome_svg::POWER_SVG.to_string()),
        "icons/refresh.svg" => Some(super::chrome_svg::REFRESH_SVG.to_string()),
        "icons/collapse_all.svg" => Some(super::chrome_svg::COLLAPSE_ALL_SVG.to_string()),
        "icons/settings.svg" | "icons/gear.svg" => {
            Some(super::chrome_svg::SETTINGS_SVG.to_string())
        }
        "icons/split.svg" => Some(super::chrome_svg::SPLIT_SVG.to_string()),
        "icons/preview.svg" => Some(super::chrome_svg::PREVIEW_SVG.to_string()),
        "icons/git_branch.svg" => Some(super::chrome_svg::GIT_BRANCH_SVG.to_string()),
        "icons/sun.svg" => Some(super::chrome_svg::SUN_SVG.to_string()),
        "icons/moon.svg" => Some(super::chrome_svg::MOON_SVG.to_string()),
        "icons/cat_paw.svg" => Some(super::chrome_svg::CAT_PAW_SVG.to_string()),
        // ---- Folders ----
        "icons/folder.svg" => Some(folder_closed()),
        "icons/folder_open.svg" => Some(folder_open()),
        // ---- Languages (3.1 & 3.2) ----
        "icons/rust.svg" => Some(RUST_SVG.to_string()),
        "icons/c.svg" => Some(C_SVG.to_string()),
        "icons/ch.svg" => Some(C_H_DOT_SVG.to_string()),
        "icons/cpp.svg" => Some(CPP_SVG.to_string()),
        "icons/go.svg" => Some(GO_SVG.to_string()),
        "icons/zig.svg" => Some(ZIG_SVG.to_string()),
        "icons/swift.svg" => Some(SWIFT_SVG.to_string()),
        "icons/cs.svg" => Some(CS_SVG.to_string()),
        "icons/fs.svg" => Some(FS_SVG.to_string()),
        "icons/java.svg" => Some(JAVA_SVG.to_string()),
        "icons/kt.svg" => Some(KOTLIN_SVG.to_string()),
        "icons/scala.svg" => Some(SCALA_SVG.to_string()),
        "icons/dart.svg" => Some(DART_SVG.to_string()),
        "icons/wasm.svg" => Some(WASM_SVG.to_string()),
        "icons/asm.svg" => Some(ASM_SVG.to_string()),
        "icons/nim.svg" => Some(NIM_SVG.to_string()),
        "icons/v.svg" => Some(V_SVG.to_string()),
        "icons/odin.svg" => Some(ODIN_SVG.to_string()),
        "icons/objc.svg" => Some(OBJC_SVG.to_string()),
        "icons/py.svg" => Some(PYTHON_SVG.to_string()),
        "icons/ipynb.svg" => Some(IPYNB_SVG.to_string()),
        "icons/rb.svg" => Some(RUBY_SVG.to_string()),
        "icons/php.svg" => Some(PHP_SVG.to_string()),
        "icons/lua.svg" => Some(LUA_SVG.to_string()),
        "icons/ex.svg" => Some(ELIXIR_SVG.to_string()),
        "icons/erl.svg" => Some(ERLANG_SVG.to_string()),
        "icons/hs.svg" => Some(HS_SVG.to_string()),
        "icons/ml.svg" => Some(ML_SVG.to_string()),
        "icons/elm.svg" => Some(ELM_SVG.to_string()),
        "icons/jl.svg" => Some(JL_SVG.to_string()),
        "icons/r.svg" => Some(R_SVG.to_string()),
        "icons/matlab.svg" => Some(MATLAB_SVG.to_string()),
        "icons/sol.svg" => Some(SOLIDITY_SVG.to_string()),
        "icons/pl.svg" => Some(PERL_SVG.to_string()),
        // ---- Web / data (3.3 - 3.5) ----
        "icons/js.svg" => Some(JS_SVG.to_string()),
        "icons/ts.svg" => Some(TS_SVG.to_string()),
        "icons/dts.svg" => Some(TS_DOT_DTS_SVG.to_string()),
        "icons/jsx.svg" => Some(JSX_SVG.to_string()),
        "icons/tsx.svg" => Some(TSX_SVG.to_string()),
        "icons/vue.svg" => Some(VUE_SVG.to_string()),
        "icons/svelte.svg" => Some(SVELTE_SVG.to_string()),
        "icons/astro.svg" => Some(ASTRO_SVG.to_string()),
        "icons/html.svg" => Some(HTML_SVG.to_string()),
        "icons/css.svg" => Some(CSS_SVG.to_string()),
        "icons/scss.svg" => Some(SCSS_SVG.to_string()),
        "icons/tailwind.svg" => Some(TAILWIND_SVG.to_string()),
        "icons/prisma.svg" => Some(PRISMA_SVG.to_string()),
        "icons/sql.svg" => Some(SQL_SVG.to_string()),
        "icons/sqlite.svg" => Some(SQLITE_SVG.to_string()),
        "icons/graphql.svg" => Some(GRAPHQL_SVG.to_string()),
        "icons/proto.svg" => Some(PROTO_SVG.to_string()),
        "icons/json.svg" => Some(JSON_SVG.to_string()),
        "icons/toml.svg" => Some(TOML_SVG.to_string()),
        "icons/cargo.toml.svg" => Some(CARGO_TOML_SVG.to_string()),
        "icons/yaml.svg" => Some(YAML_SVG.to_string()),
        "icons/xml.svg" => Some(XML_SVG.to_string()),
        "icons/env.svg" => Some(ENV_SVG.to_string()),
        "icons/ini.svg" => Some(INI_SVG.to_string()),
        "icons/csv.svg" => Some(CSV_SVG.to_string()),
        "icons/lock.svg" => Some(LOCK_SVG.to_string()),
        // ---- Files / ops (3.6 - 3.8) ----
        "icons/md.svg" => Some(MARKDOWN_SVG.to_string()),
        "icons/readme.svg" => Some(MARKDOWN_SVG.to_string()),
        "icons/txt.svg" => Some(TXT_SVG.to_string()),
        "icons/tex.svg" => Some(TEX_SVG.to_string()),
        "icons/pdf.svg" => Some(PDF_SVG.to_string()),
        "icons/rst.svg" => Some(RST_SVG.to_string()),
        "icons/license.svg" => Some(LICENSE_SVG.to_string()),
        "icons/changelog.svg" => Some(CHANGELOG_SVG.to_string()),
        "icons/sh.svg" => Some(SHELL_SVG.to_string()),
        "icons/docker.svg" => Some(DOCKER_SVG.to_string()),
        "icons/makefile.svg" => Some(BUILD_SVG.to_string()),
        "icons/tf.svg" => Some(TERRAFORM_SVG.to_string()),
        "icons/nix.svg" => Some(NIX_SVG.to_string()),
        "icons/ci.svg" => Some(CI_SVG.to_string()),
        "icons/git.svg" => Some(GIT_SVG.to_string()),
        "icons/png.svg" => Some(IMAGE_SVG.to_string()),
        "icons/svg.svg" => Some(SVG_FILE_SVG.to_string()),
        "icons/mp4.svg" => Some(VIDEO_SVG.to_string()),
        "icons/mp3.svg" => Some(AUDIO_SVG.to_string()),
        "icons/ttf.svg" => Some(FONT_SVG.to_string()),
        "icons/zip.svg" => Some(ARCHIVE_SVG.to_string()),
        "icons/bin.svg" => Some(BINARY_SVG.to_string()),
        "icons/pem.svg" => Some(KEY_SVG.to_string()),
        _ => None,
    }
}

/// Folder closed: crisp Lucide folder outline, hollow stroke-only.
fn folder_closed() -> String {
    "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"24\" height=\"24\" viewBox=\"0 0 24 24\" fill=\"none\" stroke=\"#000000\" stroke-width=\"2\" stroke-linecap=\"round\" stroke-linejoin=\"round\"><path d=\"M20 20a2 2 0 0 0 2-2V8a2 2 0 0 0-2-2h-7.9a2 2 0 0 1-1.69-.9L9.6 3.9A2 2 0 0 0 7.93 3H4a2 2 0 0 0-2 2v13a2 2 0 0 0 2 2Z\"/></svg>"
        .to_string()
}

/// Folder open: crisp Lucide folder-open outline, hollow stroke-only.
fn folder_open() -> String {
    "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"24\" height=\"24\" viewBox=\"0 0 24 24\" fill=\"none\" stroke=\"#000000\" stroke-width=\"2\" stroke-linecap=\"round\" stroke-linejoin=\"round\"><path d=\"m6 14 1.5-2.9A2 2 0 0 1 9.24 10H20a2 2 0 0 1 1.94 2.5l-1.54 6a2 2 0 0 1-1.95 1.5H4a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h3.9a2 2 0 0 1 1.69.9l.81 1.2a2 2 0 0 0 1.67.9H18a2 2 0 0 1 2 2v2\"/></svg>"
        .to_string()
}

/// Rasterize an SVG file to PNG bytes using `usvg` + `resvg`'s `tiny_skia`.
fn rasterize_svg_to_png(path: &Path) -> Option<Vec<u8>> {
    let svg_data = std::fs::read(path).ok()?;
    let tree = usvg::Tree::from_data(&svg_data, &usvg::Options::default()).ok()?;
    let size = tree.size();
    let w = size.width() as u32;
    let h = size.height() as u32;
    if w == 0 || h == 0 {
        return None;
    }
    let mut pixmap = resvg::tiny_skia::Pixmap::new(w, h)?;
    {
        let mut pixmap_mut = pixmap.as_mut();
        resvg::render(
            &tree,
            resvg::tiny_skia::Transform::default(),
            &mut pixmap_mut,
        );
    }
    let png_data = pixmap.encode_png().ok()?;
    Some(png_data)
}
