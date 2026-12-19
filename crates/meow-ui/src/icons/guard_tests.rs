//! GPUI anti-solid-square & anti-text guard test.
//!
//! Every registered file & folder SVG constant must be:
//!   - Exactly ONE `<svg` opening tag (no nested `<svg><svg`!)
//!   - viewBox="0 0 24 24", width="24", height="24"
//!   - xmlns="http://www.w3.org/2000/svg"
//!   - zero `<text`/`<tspan` tags
//!   - non-empty `d="..."` on every `<path` (real path commands: M, L, C, A, Z, etc.)
//!   - No solid-filled background `<rect`/`<circle` covering >= 18x18 area
//!     (brand silhouettes may use fill="currentColor" fill-rule="evenodd"
//!     for clean cutout shapes; Lucide/Zed icons use fill="none" stroke)
//!   - Valid fill/stroke pairing: either fill="currentColor" (filled Simple Icons)
//!     OR fill="none" stroke="currentColor" (Lucide-style stroke icons) — NEVER
//!     fill="none" on a filled Simple Icons path!

use crate::icons::chrome as chrome_mod;
use crate::icons::code as code_mod;
use crate::icons::files_ops as files_ops_mod;
use crate::icons::folders::{FOLDER_CLOSED_SVG, FOLDER_OPEN_SVG};
use crate::icons::web_data as web_data_mod;

/// Every registered file & folder SVG constant.
#[allow(dead_code)]
const ALL_SVG_CONSTS: &[&str] = &[
    // Chrome.
    chrome_mod::CHEVRON_RIGHT_SVG,
    chrome_mod::CHEVRON_DOWN_SVG,
    chrome_mod::CLOSE_SVG,
    chrome_mod::PLUS_SVG,
    chrome_mod::CAT_PAW_SVG,
    chrome_mod::SEARCH_SVG,
    chrome_mod::FILE_SEARCH_SVG,
    chrome_mod::SETTINGS_SVG,
    chrome_mod::CODE_SVG,
    chrome_mod::BOOK_OPEN_SVG,
    chrome_mod::POWER_SVG,
    chrome_mod::SPLIT_SVG,
    chrome_mod::PREVIEW_SVG,
    chrome_mod::GIT_BRANCH_SVG,
    chrome_mod::SUN_SVG,
    chrome_mod::MOON_SVG,
    // Folders.
    FOLDER_CLOSED_SVG,
    FOLDER_OPEN_SVG,
    // Languages.
    code_mod::RUST_SVG,
    code_mod::C_SVG,
    code_mod::C_H_DOT_SVG,
    code_mod::CPP_SVG,
    code_mod::GO_SVG,
    code_mod::ZIG_SVG,
    code_mod::SWIFT_SVG,
    code_mod::CS_SVG,
    code_mod::FS_SVG,
    code_mod::JAVA_SVG,
    code_mod::KOTLIN_SVG,
    code_mod::SCALA_SVG,
    code_mod::DART_SVG,
    code_mod::WASM_SVG,
    code_mod::ASM_SVG,
    code_mod::NIM_SVG,
    code_mod::V_SVG,
    code_mod::ODIN_SVG,
    code_mod::OBJC_SVG,
    code_mod::PYTHON_SVG,
    code_mod::IPYNB_SVG,
    code_mod::RUBY_SVG,
    code_mod::PHP_SVG,
    code_mod::LUA_SVG,
    code_mod::ELIXIR_SVG,
    code_mod::ERLANG_SVG,
    code_mod::HS_SVG,
    code_mod::ML_SVG,
    code_mod::ELM_SVG,
    code_mod::JL_SVG,
    code_mod::R_SVG,
    code_mod::MATLAB_SVG,
    code_mod::SOLIDITY_SVG,
    code_mod::PERL_SVG,
    // Web / data.
    web_data_mod::JS_SVG,
    web_data_mod::TS_SVG,
    web_data_mod::TS_DOT_DTS_SVG,
    web_data_mod::JSX_SVG,
    web_data_mod::TSX_SVG,
    web_data_mod::VUE_SVG,
    web_data_mod::SVELTE_SVG,
    web_data_mod::ASTRO_SVG,
    web_data_mod::HTML_SVG,
    web_data_mod::CSS_SVG,
    web_data_mod::SCSS_SVG,
    web_data_mod::TAILWIND_SVG,
    web_data_mod::PRISMA_SVG,
    web_data_mod::SQL_SVG,
    web_data_mod::SQLITE_SVG,
    web_data_mod::GRAPHQL_SVG,
    web_data_mod::PROTO_SVG,
    web_data_mod::JSON_SVG,
    web_data_mod::TOML_SVG,
    web_data_mod::CARGO_TOML_SVG,
    web_data_mod::YAML_SVG,
    web_data_mod::XML_SVG,
    web_data_mod::ENV_SVG,
    web_data_mod::INI_SVG,
    web_data_mod::CSV_SVG,
    web_data_mod::LOCK_SVG,
    // Files / ops.
    files_ops_mod::MARKDOWN_SVG,
    files_ops_mod::TXT_SVG,
    files_ops_mod::TEX_SVG,
    files_ops_mod::PDF_SVG,
    files_ops_mod::RST_SVG,
    files_ops_mod::LICENSE_SVG,
    files_ops_mod::CHANGELOG_SVG,
    files_ops_mod::SHELL_SVG,
    files_ops_mod::DOCKER_SVG,
    files_ops_mod::BUILD_SVG,
    files_ops_mod::TERRAFORM_SVG,
    files_ops_mod::NIX_SVG,
    files_ops_mod::CI_SVG,
    files_ops_mod::GIT_SVG,
    files_ops_mod::IMAGE_SVG,
    files_ops_mod::SVG_FILE_SVG,
    files_ops_mod::VIDEO_SVG,
    files_ops_mod::AUDIO_SVG,
    files_ops_mod::FONT_SVG,
    files_ops_mod::ARCHIVE_SVG,
    files_ops_mod::BINARY_SVG,
    files_ops_mod::KEY_SVG,
];
/// Check whether an SVG string uses fill="currentColor" (filled silhouette mode).
#[allow(dead_code)]
fn is_fill_mode(svg: &str) -> bool {
    svg.contains("fill=\"currentColor\"")
}
/// Check whether an SVG string uses fill="none" stroke="currentColor" (stroked outline mode).
#[allow(dead_code)]
fn is_stroke_mode(svg: &str) -> bool {
    svg.contains("fill=\"none\"") && svg.contains("stroke=\"currentColor\"")
}
#[test]
fn every_registered_svg_has_valid_structure() {
    for svg in ALL_SVG_CONSTS {
        // Exactly ONE `<svg` opening tag — no nested `<svg><svg`!
        let svg_open_count = svg.match_indices("<svg").count();
        assert!(
            svg_open_count == 1,
            "SVG must have exactly one <svg tag, found {svg_open_count}: {svg}"
        );
        assert!(
            !svg.contains("<svg><svg"),
            "SVG must not contain nested <svg><svg>: {svg}"
        );

        // Required attributes.
        assert!(
            svg.contains("xmlns=\"http://www.w3.org/2000/svg\""),
            "SVG missing xmlns: {svg}"
        );
        assert!(
            svg.contains("width=\"24\""),
            "SVG missing width=\"24\": {svg}"
        );
        assert!(
            svg.contains("height=\"24\""),
            "SVG missing height=\"24\": {svg}"
        );
        assert!(
            svg.contains("viewBox=\"0 0 24 24\""),
            "SVG missing viewBox=\"0 0 24 24\": {svg}"
        );

        // No text elements.
        assert!(!svg.contains("<text"), "SVG must not use <text: {svg}");
        assert!(!svg.contains("<tspan"), "SVG must not use <tspan: {svg}");

        // Valid fill/stroke pairing: fill mode OR stroke mode, never fill="none" alone.
        assert!(
            is_fill_mode(svg) || is_stroke_mode(svg),
            "SVG must use fill=\"currentColor\" or fill=\"none\" stroke=\"currentColor\": {svg}"
        );

        // Reject filled background rects/circles (solid-square bug), but allow
        // brand silhouettes with fill="currentColor" fill-rule="evenodd".
        assert!(
            !svg.contains("<rect fill=\"currentColor\""),
            "SVG must not have a filled rect background: {svg}"
        );
        assert!(
            !svg.contains("<circle fill=\"currentColor\""),
            "SVG must not have a filled circle background: {svg}"
        );
    }
}
#[test]
fn every_path_has_non_empty_d() {
    for svg in ALL_SVG_CONSTS {
        // Find every <path ... /> or <path ...> element and check it has a non-empty d="...".
        let mut start = 0;
        while let Some(path_start) = svg[start..].find("<path") {
            let path_start = start + path_start;
            let path_end = svg[path_start..].find('>').map(|e| path_start + e);
            if let Some(path_end) = path_end {
                let path_tag = &svg[path_start..=path_end];
                if path_tag.contains("d=\"") {
                    let d_start = path_tag.find("d=\"").unwrap() + 3;
                    let d_end = path_tag[d_start..].find('"').unwrap();
                    let d_value = &path_tag[d_start..d_start + d_end];
                    assert!(!d_value.is_empty(), "SVG path has empty d=\"\": {svg}");
                    assert!(
                        d_value.chars().any(|c| matches!(
                            c,
                            'M' | 'L' | 'C' | 'A' | 'Z' | 'm' | 'l' | 'c' | 'a' | 'z'
                        )),
                        "SVG path d=\"{d_value}\" has no path commands: {svg}"
                    );
                }
            }
            start = path_end.map(|e| e + 1).unwrap_or(path_start + 1);
            if start >= svg.len() {
                break;
            }
        }
    }
}
#[test]
fn no_invisible_fill_none_on_simple_icons() {
    // Filled Simple Icons silhouettes must NOT be wrapped in fill="none" stroke mode.
    // These are the known brand-silhouette icons that must use fill="currentColor":
    const FILLED_BRAND_ICONS: &[&str] = &[
        code_mod::RUST_SVG,
        code_mod::C_SVG,
        code_mod::C_H_DOT_SVG,
        code_mod::CPP_SVG,
        code_mod::GO_SVG,
        code_mod::ZIG_SVG,
        code_mod::SWIFT_SVG,
        code_mod::JAVA_SVG,
        code_mod::KOTLIN_SVG,
        code_mod::SCALA_SVG,
        code_mod::DART_SVG,
        code_mod::WASM_SVG,
        code_mod::CS_SVG,
        code_mod::PYTHON_SVG,
        code_mod::IPYNB_SVG,
        code_mod::RUBY_SVG,
        code_mod::PHP_SVG,
        code_mod::LUA_SVG,
        code_mod::ELIXIR_SVG,
        code_mod::ERLANG_SVG,
        code_mod::HS_SVG,
        code_mod::ML_SVG,
        code_mod::ELM_SVG,
        code_mod::JL_SVG,
        code_mod::R_SVG,
        code_mod::MATLAB_SVG,
        code_mod::SOLIDITY_SVG,
        code_mod::NIM_SVG,
        web_data_mod::JS_SVG,
        web_data_mod::TS_SVG,
        web_data_mod::TS_DOT_DTS_SVG,
        web_data_mod::JSX_SVG,
        web_data_mod::TSX_SVG,
        web_data_mod::VUE_SVG,
        web_data_mod::SVELTE_SVG,
        web_data_mod::ASTRO_SVG,
        web_data_mod::HTML_SVG,
        web_data_mod::CSS_SVG,
        web_data_mod::SCSS_SVG,
        web_data_mod::TAILWIND_SVG,
        web_data_mod::PRISMA_SVG,
        web_data_mod::SQLITE_SVG,
        web_data_mod::GRAPHQL_SVG,
        web_data_mod::JSON_SVG,
        web_data_mod::TOML_SVG,
        web_data_mod::CARGO_TOML_SVG,
        web_data_mod::YAML_SVG,
        web_data_mod::ENV_SVG,
        files_ops_mod::MARKDOWN_SVG,
        files_ops_mod::PDF_SVG,
        files_ops_mod::SHELL_SVG,
        files_ops_mod::DOCKER_SVG,
        files_ops_mod::BUILD_SVG,
        files_ops_mod::TERRAFORM_SVG,
        files_ops_mod::NIX_SVG,
        files_ops_mod::GIT_SVG,
        files_ops_mod::CHANGELOG_SVG,
        files_ops_mod::KEY_SVG,
    ];
    for svg in FILLED_BRAND_ICONS {
        assert!(
            is_fill_mode(svg),
            "Filled Simple Icons brand silhouette must use fill=\"currentColor\" (not fill=\"none\"): {svg}"
        );
        assert!(
            !svg.contains("fill=\"none\""),
            "Filled Simple Icons brand silhouette must not contain fill=\"none\": {svg}"
        );
    }
}
