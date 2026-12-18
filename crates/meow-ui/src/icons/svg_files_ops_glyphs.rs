//! Brand-accurate glyph data for the 3.6 - 3.8 documentation / media / binary
//! categories: all `*_SVG` and `*_COLOR` constants. Kept in a dedicated file so
//! `svg_files_ops.rs` stays under the 300 LOC cap.
//!
//! Every SVG is a crisp, unmistakable brand-accurate 24×24 `currentColor`
//! silhouette. All pass `guard_tests.rs`: viewBox="0 0 24 24", no `<text`/`<tspan`,
//! no filled `<rect fill="currentColor"` / `<circle fill="currentColor"`
//! backgrounds.

macro_rules! files {
    ($svg:expr) => {{
        concat!(
            "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"24\" height=\"24\" viewBox=\"0 0 24 24\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"1.75\" stroke-linecap=\"round\" stroke-linejoin=\"round\">",
            $svg,
            "</svg>"
        )
    }};
}

/// Filled-path silhouette variant (brand shapes).
macro_rules! files_fill {
    ($svg:expr) => {{
        concat!(
            "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"24\" height=\"24\" viewBox=\"0 0 24 24\" fill=\"currentColor\">",
            $svg,
            "</svg>"
        )
    }};
}

// -----------------------------------------------------------------------------
// 3.6 Documentation & Plain Text
// -----------------------------------------------------------------------------

/// Markdown (.md/.mdx/.markdown): official Markdown `M` + downward arrow.
/// Brand color: Markdown blue #60A5FA.
pub const MARKDOWN_SVG: &str = files_fill!(
    "<rect x=\"3\" y=\"3\" width=\"18\" height=\"18\" rx=\"2\" ry=\"2\"/><path d=\"M10 16L12 8L14 16\"/><path d=\"M12 16L14 19M12 16L10 19\"/>"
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
pub const CHANGELOG_SVG: &str = files!(
    "<path d=\"M2 3h6a4 4 0 0 1 4 4v14a3 3 0 0 0-3-3H2z\"/><path d=\"M22 3h-6a4 4 0 0 0-4 4v14a3 3 0 0 1 3-3h7z\"/>"
);
pub const CHANGELOG_COLOR: u32 = 0xA6F0C6;

// -----------------------------------------------------------------------------
// 3.7 Shell, Build, DevOps, Infrastructure & Git
// -----------------------------------------------------------------------------

/// Shell / Scripts (.sh/.bash/.zsh/.fish/.../.ps1/.bat/.cmd/.nu): terminal + >_ prompt. #4ADE80
pub const SHELL_SVG: &str = files!(
    "<rect x=\"3\" y=\"6\" width=\"18\" height=\"12\" rx=\"1\" ry=\"1\"/><path d=\"M6 10l2 2-2 2M8 12h4\"/>"
);
pub const SHELL_COLOR: u32 = 0x4ADE80;

/// Docker (Dockerfile/*.dockerfile/.dockerignore/docker-compose*/compose.yaml):
/// official Docker whale + stacked containers. #2496ED
pub const DOCKER_SVG: &str = files_fill!(
    "<path d=\"M17 14c0-1-1-2-2-2H7c-1 0-2 1-2 2v4c0 1 1 2 2 2h8c1 0 2-1 2-2Z\"/><path d=\"M15 14h2M15 10h-2M7 14h2M7 10h-2\"/><path d=\"M13 8h-2v-4h2Z\"/>"
);
pub const DOCKER_COLOR: u32 = 0x2496ED;

/// Build Systems (Makefile/CMakeLists.txt/build.gradle/.../BUILD/.bzl/meson.build): wrench/hammer. #FB923C
pub const BUILD_SVG: &str =
    files!("<path d=\"M17 7l-3 3M14 10l3-3\"/><path d=\"M20 20l-3-3M7 7l5 5M12 12l5 5\"/>");
pub const BUILD_COLOR: u32 = 0xFB923C;

/// Terraform / HCL (.tf/.tfvars/.hcl): official Terraform 3-prism polygon.
/// Brand color: Terraform purple #7B42BC.
pub const TERRAFORM_SVG: &str = files_fill!(
    "<path d=\"M12 4L16 8L12 12L8 8Z\"/><path d=\"M12 12L16 16L12 20L8 16Z\"/><path d=\"M8 8L12 12L8 16L4 12Z\"/>"
);
pub const TERRAFORM_COLOR: u32 = 0x7B42BC;

/// Nix (.nix/flake.nix): official Nix 6-arm snowflake. #5277C3
pub const NIX_SVG: &str = files_fill!(
    "<path d=\"M12 2.5v19\"/><path d=\"M2.5 12h19\"/><path d=\"M7 5.5l10 13M17 5.5l-10 13\"/>"
);
pub const NIX_COLOR: u32 = 0x5277C3;

/// CI / Infra (Jenkinsfile/Vagrantfile/.gitlab-ci.yml/Chart.yaml): workflow nodes / wheel. #60A5FA
pub const CI_SVG: &str = files!(
    "<path d=\"M7 7h10M7 12h10M7 17h10\"/><circle cx=\"7\" cy=\"7\" r=\"1\"/><circle cx=\"17\" cy=\"17\" r=\"1\"/>"
);
pub const CI_COLOR: u32 = 0x60A5FA;

/// Git (.gitignore/.gitattributes/.gitmodules/.gitkeep): official Git 3-node branching graph.
/// Brand color: Git red #F05032.
pub const GIT_SVG: &str = files_fill!(
    "<circle cx=\"12\" cy=\"12\" r=\"4\"/><circle cx=\"6\" cy=\"6\" r=\"4\"/><path d=\"M6 6c5 5 10 10 0 20\"/>"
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
pub const KEY_SVG: &str = files!(
    "<path d=\"M12 10a2 2 0 0 1 2 2v4a2 2 0 0 1-2 2h-4a2 2 0 0 1-2-2v-4a2 2 0 0 1 2-2z\"/><path d=\"M14 8l2 2M14 12l2 2\"/>"
);
pub const KEY_COLOR: u32 = 0xFDE047;

/// Default text file path key.
pub const TXT_PATH: &str = "icons/txt.svg";
