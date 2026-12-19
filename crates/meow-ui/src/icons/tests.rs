#![allow(unused_imports)]

//! Mandatory icon-system tests.
//!
//! 1. Exhaustive extension coverage — every representative filename resolves to
//!    a dedicated (non-generic) icon.
//! 2. Semantic folders — expected semantic colors, open vs closed SVGs differ.
//! 3. Default icon is muted/generic.
//!
//! The GPUI anti-solid-square & anti-text guard lives in `guard_tests.rs`.

use crate::icons::folders::{FOLDER_CLOSED_SVG, FOLDER_OPEN_SVG};
use crate::icons::registry::{ICON_FILE_DEFAULT, resolve_file_icon, resolve_folder_icon};

use crate::icons::code as code_mod;
use crate::icons::files_ops as files_ops_mod;
use crate::icons::web_data as web_data_mod;

// -----------------------------------------------------------------------------
// 1. Exhaustive extension coverage test.
// -----------------------------------------------------------------------------

#[test]
fn representative_filenames_resolve_to_dedicated_icons() {
    let cases: &[(&'static str, u32)] = &[
        // 3.1 Systems, compiled & low-level.
        ("main.rs", code_mod::RUST_COLOR),
        ("lib.c", code_mod::C_COLOR),
        ("lib.h", code_mod::C_COLOR),
        ("main.cpp", code_mod::CPP_COLOR),
        ("main.hpp", code_mod::CPP_COLOR),
        ("main.go", code_mod::GO_COLOR),
        ("main.zig", code_mod::ZIG_COLOR),
        ("main.swift", code_mod::SWIFT_COLOR),
        ("main.cs", code_mod::CS_COLOR),
        ("main.fs", code_mod::FS_COLOR),
        ("Main.java", code_mod::JAVA_COLOR),
        ("main.kt", code_mod::KOTLIN_COLOR),
        ("main.scala", code_mod::SCALA_COLOR),
        ("main.dart", code_mod::DART_COLOR),
        ("module.wasm", code_mod::WASM_COLOR),
        ("boot.asm", code_mod::ASM_COLOR),
        ("main.nim", code_mod::NIM_COLOR),
        ("main.v", code_mod::V_COLOR),
        ("main.odin", code_mod::ODIN_COLOR),
        ("main.m", code_mod::OBJC_COLOR),
        // 3.2 Scripting, dynamic, functional, scientific.
        ("script.py", code_mod::PYTHON_COLOR),
        ("notebook.ipynb", code_mod::IPYNB_COLOR),
        ("Gemfile", code_mod::RUBY_COLOR),
        ("index.php", code_mod::PHP_COLOR),
        ("script.lua", code_mod::LUA_COLOR),
        ("main.ex", code_mod::ELIXIR_COLOR),
        ("main.erl", code_mod::ERLANG_COLOR),
        ("Main.hs", code_mod::HS_COLOR),
        ("main.ml", code_mod::ML_COLOR),
        ("Main.elm", code_mod::ELM_COLOR),
        ("main.jl", code_mod::JL_COLOR),
        ("stats.r", code_mod::R_COLOR),
        ("contract.sol", code_mod::SOLIDITY_COLOR),
        ("script.pl", code_mod::PERL_COLOR),
        // 3.3 Web, frontend, styling.
        ("app.js", web_data_mod::JS_COLOR),
        ("app.ts", web_data_mod::TS_COLOR),
        ("types.d.ts", web_data_mod::TS_DOT_DTS_COLOR),
        ("app.jsx", web_data_mod::JSX_COLOR),
        ("app.tsx", web_data_mod::TSX_COLOR),
        ("App.vue", web_data_mod::VUE_COLOR),
        ("component.svelte", web_data_mod::SVELTE_COLOR),
        ("site.astro", web_data_mod::ASTRO_COLOR),
        ("index.html", web_data_mod::HTML_COLOR),
        ("style.css", web_data_mod::CSS_COLOR),
        ("style.scss", web_data_mod::SCSS_COLOR),
        ("tailwind.config.js", web_data_mod::TAILWIND_COLOR),
        // 3.4 Databases, ORMs, APIs & schemas.
        ("schema.prisma", web_data_mod::PRISMA_COLOR),
        ("query.sql", web_data_mod::SQL_COLOR),
        ("data.sqlite", web_data_mod::SQLITE_COLOR),
        ("schema.graphql", web_data_mod::GRAPHQL_COLOR),
        ("service.proto", web_data_mod::PROTO_COLOR),
        // 3.5 Config, data & markup.
        ("package.json", web_data_mod::PACKAGE_JSON_COLOR),
        ("tsconfig.json", web_data_mod::TSCONFIG_COLOR),
        ("Cargo.toml", web_data_mod::CARGO_TOML_COLOR),
        ("config.yaml", web_data_mod::YAML_COLOR),
        ("data.xml", web_data_mod::XML_COLOR),
        (".env", web_data_mod::ENV_COLOR),
        ("config.ini", web_data_mod::INI_COLOR),
        ("data.csv", web_data_mod::CSV_COLOR),
        ("Cargo.lock", web_data_mod::LOCK_COLOR),
        // 3.6 Documentation & plain text.
        ("readme.md", files_ops_mod::README_COLOR),
        ("README.md", files_ops_mod::README_COLOR),
        ("notes.txt", files_ops_mod::TXT_COLOR),
        ("main.tex", files_ops_mod::TEX_COLOR),
        ("paper.pdf", files_ops_mod::PDF_COLOR),
        ("notes.rst", files_ops_mod::RST_COLOR),
        ("LICENSE", files_ops_mod::LICENSE_COLOR),
        ("CHANGELOG.md", files_ops_mod::CHANGELOG_COLOR),
        // 3.7 Shell, build, DevOps, infra & git.
        ("run.sh", files_ops_mod::SHELL_COLOR),
        ("Dockerfile", files_ops_mod::DOCKER_COLOR),
        ("Makefile", files_ops_mod::BUILD_COLOR),
        ("main.tf", files_ops_mod::TERRAFORM_COLOR),
        ("flake.nix", files_ops_mod::NIX_COLOR),
        ("Jenkinsfile", files_ops_mod::CI_COLOR),
        (".gitignore", files_ops_mod::GIT_COLOR),
        // 3.8 Media, vector, fonts, archives, binaries & security.
        ("photo.png", files_ops_mod::IMAGE_COLOR),
        ("logo.svg", files_ops_mod::SVG_FILE_COLOR),
        ("video.mp4", files_ops_mod::VIDEO_COLOR),
        ("song.mp3", files_ops_mod::AUDIO_COLOR),
        ("font.ttf", files_ops_mod::FONT_COLOR),
        ("archive.zip", files_ops_mod::ARCHIVE_COLOR),
        ("app.bin", files_ops_mod::BINARY_COLOR),
        ("key.pem", files_ops_mod::KEY_COLOR),
    ];

    for (name, expected_color) in cases {
        let spec = resolve_file_icon(name);
        assert!(
            spec.path != ICON_FILE_DEFAULT.path || spec.color != ICON_FILE_DEFAULT.color,
            "{name} resolved to the generic fallback icon"
        );
        assert_eq!(
            spec.color, *expected_color,
            "{name} should resolve to {expected_color:06X}, got {:06X}",
            spec.color
        );
    }
}

// -----------------------------------------------------------------------------
// 1b. Language showcase fixture coverage — every file in tests/fixtures/languages/
// resolves to a dedicated (non-generic) icon.
// -----------------------------------------------------------------------------

#[test]
fn language_showcase_fixtures_resolve_to_dedicated_icons() {
    let manifest_dir = env!("CARGO_MANIFEST_DIR");
    let fixtures_dir = std::path::Path::new(manifest_dir).join("../../tests/fixtures/languages");

    assert!(
        fixtures_dir.is_dir(),
        "language showcase fixture directory must exist: {:?}",
        fixtures_dir
    );

    let mut non_generic = 0usize;
    let mut total = 0usize;

    for entry in std::fs::read_dir(&fixtures_dir).expect("read languages fixture dir") {
        let entry = entry.expect("read fixture entry");
        let path = entry.path();
        if !path.is_file() {
            continue;
        }
        let name = path.file_name().unwrap().to_string_lossy().to_string();
        total += 1;

        let spec = resolve_file_icon(&name);
        assert!(
            spec.path != ICON_FILE_DEFAULT.path,
            "fixture '{name}' resolved to the generic fallback icon"
        );
        non_generic += 1;
    }

    assert!(
        total > 0,
        "language showcase fixture directory must contain files"
    );
    assert_eq!(
        non_generic, total,
        "all {total} language showcase fixtures must resolve to dedicated icons"
    );
}

// -----------------------------------------------------------------------------
// 2. Semantic folder test.
// -----------------------------------------------------------------------------

#[test]
fn semantic_folders_resolve_to_expected_colors() {
    let cases: &[(&'static str, u32, u32)] = &[
        ("src", 0xA6F0C6, 0xA6F0C6),
        ("crates", 0xA6F0C6, 0xA6F0C6),
        ("tests", 0xC4B5FD, 0xC4B5FD),
        ("docs", 0x7DD3FC, 0x7DD3FC),
        ("assets", 0xF9A8D4, 0xF9A8D4),
        ("prisma", 0x5EEAD4, 0x5EEAD4),
        ("config", 0xFBBF24, 0xFBBF24),
        ("target", 0x525C70, 0x525C70),
        ("node_modules", 0x525C70, 0x525C70),
        ("db", 0x5EEAD4, 0x5EEAD4),
        ("api", 0x60A5FA, 0x60A5FA),
    ];

    for (name, closed, open) in cases {
        let c_spec = resolve_folder_icon(name, false);
        let o_spec = resolve_folder_icon(name, true);
        assert_eq!(c_spec.color, *closed, "folder {name} closed color mismatch");
        assert_eq!(o_spec.color, *open, "folder {name} open color mismatch");
        assert_ne!(
            c_spec.path, o_spec.path,
            "folder {name} open/closed SVGs must differ"
        );
    }
}

#[test]
fn unknown_folder_resolves_to_default() {
    let spec = resolve_folder_icon("weird_name", false);
    assert_eq!(spec.color, 0x7E8AA2);
    assert_eq!(spec.path, "icons/folder.svg");
}

#[test]
fn default_icon_is_muted_generic() {
    assert_eq!(ICON_FILE_DEFAULT.color, 0x8993A5);
    assert_eq!(ICON_FILE_DEFAULT.path, "icons/txt.svg");
}

// -----------------------------------------------------------------------------
// 4. GPUI rasterization guard — every filled icon must produce opaque pixels
//    through usvg. If usvg does not inherit fill="#000000" from <svg> to child
//    <path> elements, the rendered pixmap will be fully transparent and the
//    icon will be invisible in GPUI (which converts to an alpha mask).
// -----------------------------------------------------------------------------

#[test]
fn every_filled_icon_renders_opaque_pixels_through_usvg() {
    use crate::icons::guard_tests::FILLED_BRAND_ICONS;
    use resvg::tiny_skia::Pixmap;

    for svg in FILLED_BRAND_ICONS {
        let tree = usvg::Tree::from_data(svg.as_bytes(), &usvg::Options::default())
            .unwrap_or_else(|e| panic!("usvg failed to parse {svg}: {e}"));
        let size = tree.size();
        let mut pixmap = Pixmap::new(size.width() as u32, size.height() as u32)
            .unwrap_or_else(|| panic!("Pixmap::new failed for {svg}"));
        resvg::render(&tree, Default::default(), &mut pixmap.as_mut());

        let opaque = pixmap.pixels().iter().any(|p| p.alpha() > 0);
        assert!(
            opaque,
            "SVG renders no opaque pixels through usvg — icon will be invisible: {svg}"
        );
    }
}
