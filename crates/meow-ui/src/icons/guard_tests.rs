//! GPUI anti-solid-square & anti-text guard test.
//!
//! Every registered file & folder SVG constant must be:
//!   - viewBox="0 0 24 24"
//!   - zero `<text`/`<tspan` tags
//!   - No solid-filled background `<rect`/`<circle` covering >= 18x18 area
//!     (brand silhouettes may use fill="currentColor" fill-rule="evenodd"
//!     for clean cutout shapes; Lucide/Zed icons use fill="none" stroke)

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

#[test]
fn every_registered_svg_is_hollow_stroke_only() {
    for svg in ALL_SVG_CONSTS {
        assert!(
            svg.contains("viewBox=\"0 0 24 24\""),
            "SVG missing viewBox=\"0 0 24 24\": {svg}"
        );
        assert!(!svg.contains("<text"), "SVG must not use <text: {svg}");
        assert!(!svg.contains("<tspan"), "SVG must not use <tspan: {svg}");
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
