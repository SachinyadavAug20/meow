//! Icon-system guard tests: every registered SVG is a single valid `<svg>`
//! document (viewBox="0 0 24 24", width/height="24", xmlns), no `<text`/`<tspan`,
//! non-empty `d="..."` on every `<path`, valid fill/stroke pairing, never
//! `currentColor` (usvg cannot resolve it → invisible).

use crate::icons::chrome_svg as chrome_svg_mod;
use crate::icons::code as code_mod;
use crate::icons::files_ops as files_ops_mod;
use crate::icons::folders::{FOLDER_CLOSED_SVG, FOLDER_OPEN_SVG};
use crate::icons::web_data as web_data_mod;

#[allow(dead_code)]
const ALL_SVG_CONSTS: &[&str] = &[
    FOLDER_CLOSED_SVG,
    FOLDER_OPEN_SVG,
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
    web_data_mod::ENV_SVG,
    web_data_mod::INI_SVG,
    web_data_mod::CSV_SVG,
    web_data_mod::LOCK_SVG,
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

#[allow(dead_code)]
fn is_fill(svg: &str) -> bool {
    svg.contains("fill=\"#000000\"")
}
#[allow(dead_code)]
fn is_stroke(svg: &str) -> bool {
    svg.contains("fill=\"none\"") && svg.contains("stroke=\"#000000\"")
}

#[allow(dead_code)]
pub(crate) const FILLED_BRAND_ICONS: &[&str] = &[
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

#[test]
fn every_registered_svg_has_valid_structure() {
    for svg in ALL_SVG_CONSTS {
        assert!(!svg.contains("currentColor"), "cur: {svg}");
        assert_eq!(svg.match_indices("<svg").count(), 1, "one svg: {svg}");
        assert!(!svg.contains("<svg><svg"), "nested svg: {svg}");
        assert!(
            svg.contains("xmlns=\"http://www.w3.org/2000/svg\""),
            "xmlns: {svg}"
        );
        assert!(svg.contains("width=\"24\""), "width: {svg}");
        assert!(svg.contains("height=\"24\""), "height: {svg}");
        assert!(svg.contains("viewBox=\"0 0 24 24\""), "viewBox: {svg}");
        assert!(!svg.contains("<text"), "no text: {svg}");
        assert!(!svg.contains("<tspan"), "no tspan: {svg}");
        assert!(is_fill(svg) || is_stroke(svg), "fill/stroke: {svg}");
        assert!(!svg.contains("<rect fill=\"#000000\""), "no rect bg: {svg}");
        assert!(
            !svg.contains("<circle fill=\"#000000\""),
            "no circle bg: {svg}"
        );
    }
}

#[test]
fn every_path_has_non_empty_d() {
    for svg in ALL_SVG_CONSTS {
        let mut start = 0;
        while let Some(p) = svg[start..].find("<path") {
            let p = start + p;
            let end = svg[p..].find('>').map(|e| p + e);
            if let Some(end) = end {
                let tag = &svg[p..=end];
                if tag.contains("d=\"") {
                    let d = &tag[tag.find("d=\"").unwrap() + 3..];
                    let d = &d[..d.find('"').unwrap()];
                    assert!(!d.is_empty(), "empty d: {svg}");
                    assert!(
                        d.chars().any(|c| matches!(
                            c,
                            'M' | 'L' | 'C' | 'A' | 'Z' | 'm' | 'l' | 'c' | 'a' | 'z'
                        )),
                        "no cmd: {svg}"
                    );
                }
            }
            start = end.map(|e| e + 1).unwrap_or(p + 1);
            if start >= svg.len() {
                break;
            }
        }
    }
}

#[test]
fn no_invisible_fill_none_on_simple_icons() {
    for svg in FILLED_BRAND_ICONS {
        assert!(is_fill(svg), "brand fill: {svg}");
        assert!(!svg.contains("fill=\"none\""), "brand no fill=none: {svg}");
    }
}

#[allow(dead_code)]
const CHROME_STROKE_ICONS: &[&str] = &[
    chrome_svg_mod::CHEVRON_RIGHT_SVG,
    chrome_svg_mod::CHEVRON_DOWN_SVG,
    chrome_svg_mod::CHEVRON_UP_SVG,
    chrome_svg_mod::CLOSE_SVG,
    chrome_svg_mod::PLUS_SVG,
    chrome_svg_mod::SEARCH_SVG,
    chrome_svg_mod::FILE_SEARCH_SVG,
    chrome_svg_mod::SETTINGS_SVG,
    chrome_svg_mod::CODE_SVG,
    chrome_svg_mod::BOOK_OPEN_SVG,
    chrome_svg_mod::CAT_PAW_SVG,
    chrome_svg_mod::POWER_SVG,
    chrome_svg_mod::REFRESH_SVG,
    chrome_svg_mod::COLLAPSE_ALL_SVG,
    chrome_svg_mod::SPLIT_SVG,
    chrome_svg_mod::PREVIEW_SVG,
    chrome_svg_mod::GIT_BRANCH_SVG,
    chrome_svg_mod::SUN_SVG,
    chrome_svg_mod::MOON_SVG,
];

#[allow(dead_code)]
const CHROME_BRAND_ICONS: &[&str] = &[
    chrome_svg_mod::CAT_LOGO_SVG,
    chrome_svg_mod::CAT_LOGO_LIGHT_SVG,
];

#[test]
fn every_chrome_icon_renders_opaque_pixels_through_usvg() {
    use resvg::tiny_skia::Pixmap;
    for svg in CHROME_STROKE_ICONS.iter().chain(CHROME_BRAND_ICONS.iter()) {
        assert!(!svg.contains("currentColor"), "cc: {svg}");
        assert!(
            svg.contains("<svg ") && svg.contains("</svg>"),
            "svg doc: {svg}"
        );
        let tree = usvg::Tree::from_data(svg.as_bytes(), &usvg::Options::default())
            .unwrap_or_else(|e| panic!("usvg: {e}\n{svg}"));
        let size = tree.size();
        let mut pixmap = Pixmap::new(size.width() as u32, size.height() as u32)
            .unwrap_or_else(|| panic!("pixmap: {svg}"));
        resvg::render(&tree, Default::default(), &mut pixmap.as_mut());
        assert!(
            pixmap.pixels().iter().any(|p| p.alpha() > 0),
            "opaque: {svg}"
        );
    }
}

#[test]
fn every_chrome_stroke_icon_uses_explicit_black_stroke() {
    for svg in CHROME_STROKE_ICONS {
        assert!(!svg.contains("currentColor"), "cc: {svg}");
        assert!(
            svg.contains("fill=\"none\"") && svg.contains("stroke=\"#000000\""),
            "stroke: {svg}"
        );
    }
}
