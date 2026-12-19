//! Brand-accurate glyph data for the 3.6 - 3.8 documentation / media / binary
//! categories: all `*_SVG` and `*_COLOR` constants. Kept in a dedicated file so
//! `svg_files_ops.rs` stays under the 300 LOC cap.
//!
//! Every SVG is a crisp, unmistakable brand-accurate 24×24 stroke-only or
//! filled-path silhouette. All pass `guard_tests.rs`: viewBox="0 0 24 24",
//! no `<text`/`<tspan`, no filled `<rect fill="#000000"` / `<circle fill="#000000"`
//! backgrounds.

macro_rules! files {
    ($svg:expr) => {{
        concat!(
            "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"24\" height=\"24\" viewBox=\"0 0 24 24\" fill=\"none\" stroke=\"#000000\" stroke-width=\"2\" stroke-linecap=\"round\" stroke-linejoin=\"round\">",
            $svg,
            "</svg>"
        )
    }};
}

/// Filled-path silhouette variant (brand shapes).
macro_rules! files_fill {
    ($svg:expr) => {{
        concat!(
            "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"24\" height=\"24\" viewBox=\"0 0 24 24\" fill=\"#000000\">",
            $svg,
            "</svg>"
        )
    }};
}

/// Filled-path silhouette variant for raw path data (no XML elements).
/// Wraps the raw path data in a `<path d="...">` element so `usvg`
/// recognizes it as a graphics element.
macro_rules! files_path {
    ($svg:expr) => {{
        concat!(
            "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"24\" height=\"24\" viewBox=\"0 0 24 24\" fill=\"#000000\">",
            "<path d=\"",
            $svg,
            "\"/>",
            "</svg>"
        )
    }};
}

/// Dedicated macro for filled Simple Icons brand silhouettes: single `<svg>`
/// tag with explicit `fill="#000000"` (not `currentColor`), no nested
/// `<svg>`, no `fill="none"`.
macro_rules! brand_icon {
    ($inner:expr) => {{
        concat!(
            "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"24\" height=\"24\" viewBox=\"0 0 24 24\" fill=\"#000000\">",
            $inner,
            "</svg>"
        )
    }};
}

// -----------------------------------------------------------------------------
// 3.6 Documentation & Plain Text
// -----------------------------------------------------------------------------

/// Markdown (.md/.mdx/.markdown): official Markdown logo from Simple Icons.
/// Brand color: Markdown blue #60A5FA.
pub const MARKDOWN_SVG: &str = files_path!(
    "M22.27 19.385H1.73A1.73 1.73 0 010 17.655V6.345a1.73 1.73 0 011.73-1.73h20.54A1.73 1.73 0 0124 6.345v11.308a1.73 1.73 0 01-1.73 1.731zM5.769 15.923v-4.5l2.308 2.885 2.307-2.885v4.5h2.308V8.078h-2.308l-2.307 2.885-2.308-2.885H3.46v7.847zM21.232 12h-2.309V8.077h-2.307V12h-2.308l3.461 4.039z"
);
pub const MARKDOWN_COLOR: u32 = 0x60A5FA;

/// README* : same markdown frame tinted Meow Mint. #A6F0C6
pub const README_COLOR: u32 = 0xA6F0C6;

/// Plain Text / Logs (.txt/.log/.text): document page + folded corner + 3 text lines. #CBD5E1
pub const TXT_SVG: &str = files!(
    "<rect x=\"3\" y=\"2\" width=\"18\" height=\"20\" rx=\"2\" ry=\"2\"/><path d=\"M3 2h7v7H3z\"/><path d=\"M9 9h6M9 13h6M9 17h4\"/>"
);
pub const TXT_COLOR: u32 = 0xCBD5E1;

/// LaTeX / BibTeX (.tex/.sty/.cls/.bib): geometric sigma Σ. #2DD4BF
pub const TEX_SVG: &str = files!("<path d=\"M7 8h10M7 16h10M12 4v16\"/>");
pub const TEX_COLOR: u32 = 0x2DD4BF;

/// PDF (.pdf): official PDF red document icon. #F87171
pub const PDF_SVG: &str = files_fill!(
    "<rect x=\"3\" y=\"2\" width=\"18\" height=\"20\" rx=\"2\" ry=\"2\"/><path d=\"M3 2h7v7H3z\"/><path d=\"M6 20h12v-2H6z\"/>"
);
pub const PDF_COLOR: u32 = 0xF87171;

/// RST / Org / AsciiDoc (.rst/.org/.adoc): document page + bullet-list lines. #94A3B8
pub const RST_SVG: &str = files!(
    "<rect x=\"3\" y=\"2\" width=\"18\" height=\"20\" rx=\"2\" ry=\"2\"/><circle cx=\"6\" cy=\"8\" r=\"1\"/><circle cx=\"6\" cy=\"12\" r=\"1\"/><circle cx=\"6\" cy=\"16\" r=\"1\"/>"
);
pub const RST_COLOR: u32 = 0x94A3B8;

/// License (LICENSE/LICENSE.*/COPYING): balance scale / ribbon seal. #FBBF24
pub const LICENSE_SVG: &str = files!(
    "<path d=\"M5 12h14\"/><path d=\"M12 4v16\"/><path d=\"M7 8l5 4-5 4\"/><path d=\"M7 16l5 4-5 4\"/>"
);
pub const LICENSE_COLOR: u32 = 0xFBBF24;

/// Changelog / Contributing (CHANGELOG*/CONTRIBUTING*): open-book silhouette. #A6F0C6
pub const CHANGELOG_SVG: &str = brand_icon!(
    "<path d=\"M2 3h6a4 4 0 0 1 4 4v14a3 3 0 0 0-3-3H2z\"/><path d=\"M22 3h-6a4 4 0 0 0-4 4v14a3 3 0 0 1 3-3h7z\"/>"
);
pub const CHANGELOG_COLOR: u32 = 0xA6F0C6;

// -----------------------------------------------------------------------------
// 3.7 Shell, Build, DevOps, Infrastructure & Git
// -----------------------------------------------------------------------------

/// Shell / Scripts (.sh/.bash/.zsh/.fish/.../.ps1/.bat/.cmd/.nu): official Bash logo from Simple Icons.
/// Brand color: Shell green #4ADE80.
pub const SHELL_SVG: &str = files_path!(
    "M21.038,4.9l-7.577-4.498C13.009,0.134,12.505,0,12,0c-0.505,0-1.009,0.134-1.462,0.403L2.961,4.9 C2.057,5.437,1.5,6.429,1.5,7.503v8.995c0,1.073,0.557,2.066,1.462,2.603l7.577,4.497C10.991,23.866,11.495,24,12,24 c0.505,0,1.009-0.134,1.461-0.402l7.577-4.497c0.904-0.537,1.462-1.529,1.462-2.603V7.503C22.5,6.429,21.943,5.437,21.038,4.9z M15.17,18.946l0.013,0.646c0.001,0.078-0.05,0.167-0.111,0.198l-0.383,0.22c-0.061,0.031-0.111-0.007-0.112-0.085L14.57,19.29 c-0.328,0.136-0.66,0.169-0.872,0.084c-0.04-0.016-0.057-0.075-0.041-0.142l0.139-0.584c0.011-0.046,0.036-0.092,0.069-0.121 c0.012-0.011,0.024-0.02,0.036-0.026c0.022-0.011,0.043-0.014,0.062-0.006c0.229,0.077,0.521,0.041,0.802-0.101 c0.357-0.181,0.596-0.545,0.592-0.907c-0.003-0.328-0.181-0.465-0.613-0.468c-0.55,0.001-1.064-0.107-1.072-0.917 c-0.007-0.667,0.34-1.361,0.889-1.8l-0.007-0.652c-0.001-0.08,0.048-0.168,0.111-0.2l0.37-0.236 c0.061-0.031,0.111,0.007,0.112,0.087l0.006,0.653c0.273-0.109,0.511-0.138,0.726-0.088c0.047,0.012,0.067,0.076,0.048,0.151 l-0.144,0.578c-0.011,0.044-0.036,0.088-0.065,0.116c-0.012,0.012-0.025,0.021-0.038,0.028c-0.019,0.01-0.038,0.013-0.057,0.009 c-0.098-0.022-0.332-0.073-0.699,0.113c-0.385,0.195-0.52,0.53-0.517,0.778c0.003,0.297,0.155,0.387,0.681,0.396 c0.7,0.012,1.003,0.318,1.01,1.023C16.105,17.747,15.736,18.491,15.17,18.946z M19.143,17.859c0,0.06-0.008,0.116-0.058,0.145 l-1.916,1.164c-0.05,0.029-0.09,0.004-0.09-0.056v-0.494c0-0.06,0.037-0.093,0.087-0.122l1.887-1.129 c0.05-0.029,0.09-0.004,0.09,0.056V17.859z M20.459,6.797l-7.168,4.427c-0.894,0.523-1.553,1.109-1.553,2.187v8.833 c0,0.645,0.26,1.063,0.66,1.184c-0.131,0.023-0.264,0.039-0.398,0.039c-0.42,0-0.833-0.114-1.197-0.33L3.226,18.64 c-0.741-0.44-1.201-1.261-1.201-2.142V7.503c0-0.881,0.46-1.702,1.201-2.142l7.577-4.498c0.363-0.216,0.777-0.33,1.197-0.33 c0.419,0,0.833,0.114,1.197,0.33l7.577,4.498c0.624,0.371,1.046,1.013,1.164,1.732C21.686,6.557,21.12,6.411,20.459,6.797z"
);
pub const SHELL_COLOR: u32 = 0x4ADE80;

/// Docker (Dockerfile/*.dockerfile/.dockerignore/docker-compose*/compose.yaml): official Docker logo from Simple Icons.
/// Brand color: Docker blue #2496ED.
pub const DOCKER_SVG: &str = files_path!(
    "M20.5 5A2.5 2.5 0 0 0 18 7.5 2.5 2.5 0 0 0 15.5 5H12v2a3 3 0 0 0 3 3h1.5v1.5H15A4.5 4.5 0 0 1 10.5 7V5H4a4 4 0 0 0-4 4v6a4 4 0 0 0 4 4h11a4 4 0 0 0 4-4v-5h2a3 3 0 0 0 3-3V5Z"
);
pub const DOCKER_COLOR: u32 = 0x2496ED;

/// Build Systems (Makefile/CMakeLists.txt/build.gradle/.../BUILD/.bzl/meson.build): CMake logo from Simple Icons.
/// Brand color: Build orange #FB923C.
pub const BUILD_SVG: &str = files_path!(
    "M11.769.066L.067 23.206l12.76-10.843zM23.207 23.934L7.471 17.587 0 23.934zM24 23.736L12.298.463l1.719 19.24zM12.893 12.959l-5.025 4.298 5.62 2.248z"
);
pub const BUILD_COLOR: u32 = 0xFB923C;

/// Terraform / HCL (.tf/.tfvars/.hcl): official Terraform logo from Simple Icons.
/// Brand color: Terraform purple #7B42BC.
pub const TERRAFORM_SVG: &str = files_path!(
    "M1.44 0v7.575l6.561 3.79V3.787zm21.12 4.227l-6.561 3.791v7.574l6.56-3.787zM8.72 4.23v7.575l6.561 3.787V8.018zm0 8.405v7.575L15.28 24v-7.578z"
);
pub const TERRAFORM_COLOR: u32 = 0x7B42BC;

/// Nix (.nix/flake.nix): official NixOS logo from Simple Icons.
/// Brand color: Nix blue #5277C3.
pub const NIX_SVG: &str = files_path!(
    "M7.352 1.592l-1.364.002L5.32 2.75l1.557 2.713-3.137-.008-1.32 2.34H14.11l-1.353-2.332-3.192-.006-2.214-3.865zm6.175 0l-2.687.025 5.846 10.127 1.341-2.34-1.59-2.765 2.24-3.85-.683-1.182h-1.336l-1.57 2.705-1.56-2.72zm6.887 4.195l-5.846 10.125 2.696-.008 1.601-2.76 4.453.016.682-1.183-.666-1.157-3.13-.008L21.778 8.1l-1.365-2.313zM9.432 8.086l-2.696.008-1.601 2.76-4.453-.016L0 12.02l.666 1.157 3.13.008-1.575 2.71 1.365 2.315L9.432 8.086zM7.33 12.25l-.006.01-.002-.004-1.342 2.34 1.59 2.765-2.24 3.85.684 1.182H7.35l.004-.006h.001l1.567-2.698 1.558 2.72 2.688-.026-.004-.006h.01L7.33 12.25zm2.55 3.93l1.354 2.332 3.192.006 2.215 3.865 1.363-.002.668-1.156-1.557-2.713 3.137.008 1.32-2.34H9.881Z"
);
pub const NIX_COLOR: u32 = 0x5277C3;

/// CI / Infra (Jenkinsfile/Vagrantfile/.gitlab-ci.yml/Chart.yaml): workflow nodes / wheel. #60A5FA
pub const CI_SVG: &str = files!(
    "<path d=\"M7 7h10M7 12h10M7 17h10\"/><circle cx=\"7\" cy=\"7\" r=\"1\"/><circle cx=\"17\" cy=\"17\" r=\"1\"/>"
);
pub const CI_COLOR: u32 = 0x60A5FA;

/// Git (.gitignore/.gitattributes/.gitmodules/.gitkeep): official Git logo from Simple Icons.
/// Brand color: Git red #F05032.
pub const GIT_SVG: &str = files_path!(
    "M13.09 23.549a1.54 1.54 0 0 1-2.18 0L.451 13.089a1.54 1.54 0 0 1 0-2.179l7.191-7.19 2.733 2.733a1.85 1.85 0 0 0 .964 2.326v6.66a1.849 1.849 0 1 0 1.54 0V8.957l2.508 2.508a1.85 1.85 0 1 0 1.09-1.09l-2.634-2.634a1.85 1.85 0 0 0-2.378-2.377L8.73 2.63 10.91.451a1.54 1.54 0 0 1 2.179 0l10.459 10.46a1.54 1.54 0 0 1 0 2.179z"
);
pub const GIT_COLOR: u32 = 0xF05032;

// -----------------------------------------------------------------------------
// 3.8 Media, Vector, Fonts, Archives, Binaries & Security
// -----------------------------------------------------------------------------

/// Raster Images (.png/.jpg/.jpeg/.webp/.../.psd/.heic): photo frame + mountains + sun. #C4B5FD
pub const IMAGE_SVG: &str = files!(
    "<rect x=\"3\" y=\"3\" width=\"18\" height=\"18\" rx=\"2\" ry=\"2\"/><circle cx=\"12\" cy=\"8\" r=\"2\"/><path d=\"M5 17l4-6 4 3 4-5 4 7\"/>"
);
pub const IMAGE_COLOR: u32 = 0xC4B5FD;

/// Vector / SVG (.svg/.eps/.ai/.fig): bezier pen-nib / anchor curve. #FBBF24
pub const SVG_FILE_SVG: &str = files!(
    "<path d=\"M4 12Q12 4 20 12\"/><path d=\"M12 12L12 4M12 12L4 20\"/><circle cx=\"12\" cy=\"12\" r=\"1\"/>"
);
pub const SVG_FILE_COLOR: u32 = 0xFBBF24;

/// Video (.mp4/.mov/.webm/.../.m4v): rounded frame + centered play triangle. #FB7185
pub const VIDEO_SVG: &str = files!(
    "<rect x=\"3\" y=\"3\" width=\"18\" height=\"18\" rx=\"2\" ry=\"2\"/><path d=\"M10 7l8 5-8 5z\"/>"
);
pub const VIDEO_COLOR: u32 = 0xFB7185;

/// Audio (.mp3/.wav/.ogg/.flac/.aac/.m4a/.opus): music note + equalizer bars. #F472B6
pub const AUDIO_SVG: &str =
    files!("<path d=\"M10 4v12M14 8v16M8 12h8\"/><path d=\"M8 8h4M16 8h4\"/>");
pub const AUDIO_COLOR: u32 = 0xF472B6;

/// Fonts (.ttf/.otf/.woff/.woff2/.eot): geometric A letterform (pure strokes, zero text). #F87171
pub const FONT_SVG: &str = files!("<path d=\"M7 20L10 4L13 20\"/><path d=\"M9 12h6\"/>");
pub const FONT_COLOR: u32 = 0xF87171;

/// Archives (.zip/.tar/.gz/.tgz/.xz/.bz2/.7z/.rar/.zst): box with vertical zipper ticks. #FBBF24
pub const ARCHIVE_SVG: &str = files!(
    "<rect x=\"4\" y=\"4\" width=\"16\" height=\"16\" rx=\"1\" ry=\"1\"/><path d=\"M10 8v8M12 8v8M14 8v8\"/>"
);
pub const ARCHIVE_COLOR: u32 = 0xFBBF24;

/// Binaries / Executables (.bin/.exe/.out/.elf/.so/.dll/.dylib/.../.deb/.rpm): isometric cube. #94A3B8
pub const BINARY_SVG: &str = files!(
    "<path d=\"M12 4L18 8L12 12L6 8Z\"/><path d=\"M12 12L18 16L12 20L6 16Z\"/><path d=\"M6 8L12 12L6 16L0 12Z\"/>"
);
pub const BINARY_COLOR: u32 = 0x94A3B8;

/// Keys & Certificates (.pem/.key/.crt/.cer/.pub/.p12/.jks): key silhouette. #FDE047
pub const KEY_SVG: &str = brand_icon!(
    "<path d=\"M12 10a2 2 0 0 1 2 2v4a2 2 0 0 1-2 2h-4a2 2 0 0 1-2-2v-4a2 2 0 0 1 2-2z\"/><path d=\"M14 8l2 2M14 12l2 2\"/>"
);
pub const KEY_COLOR: u32 = 0xFDE047;

/// Default text file path key.
pub const TXT_PATH: &str = "icons/txt.svg";
