//! Files / ops spec + render for the 3.6 - 3.8 categories.
//! All `*_SVG` / `*_COLOR` constants live in `svg_files_ops_glyphs` and are
//! re-exported here.

pub use super::svg_files_ops_glyphs::*;

// -----------------------------------------------------------------------------
// File / ops spec + render.
// -----------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FilesOpsIcon {
    Markdown,
    Readme,
    Txt,
    Tex,
    Pdf,
    Rst,
    License,
    Changelog,
    Shell,
    Docker,
    Build,
    Terraform,
    Nix,
    Ci,
    Git,
    Image,
    SvgFile,
    Video,
    Audio,
    Font,
    Archive,
    Binary,
    Key,
}

pub fn files_ops_svg(icon: FilesOpsIcon) -> &'static str {
    match icon {
        FilesOpsIcon::Markdown => MARKDOWN_SVG,
        FilesOpsIcon::Readme => MARKDOWN_SVG,
        FilesOpsIcon::Txt => TXT_SVG,
        FilesOpsIcon::Tex => TEX_SVG,
        FilesOpsIcon::Pdf => PDF_SVG,
        FilesOpsIcon::Rst => RST_SVG,
        FilesOpsIcon::License => LICENSE_SVG,
        FilesOpsIcon::Changelog => CHANGELOG_SVG,
        FilesOpsIcon::Shell => SHELL_SVG,
        FilesOpsIcon::Docker => DOCKER_SVG,
        FilesOpsIcon::Build => BUILD_SVG,
        FilesOpsIcon::Terraform => TERRAFORM_SVG,
        FilesOpsIcon::Nix => NIX_SVG,
        FilesOpsIcon::Ci => CI_SVG,
        FilesOpsIcon::Git => GIT_SVG,
        FilesOpsIcon::Image => IMAGE_SVG,
        FilesOpsIcon::SvgFile => SVG_FILE_SVG,
        FilesOpsIcon::Video => VIDEO_SVG,
        FilesOpsIcon::Audio => AUDIO_SVG,
        FilesOpsIcon::Font => FONT_SVG,
        FilesOpsIcon::Archive => ARCHIVE_SVG,
        FilesOpsIcon::Binary => BINARY_SVG,
        FilesOpsIcon::Key => KEY_SVG,
    }
}

pub fn files_ops_color(icon: FilesOpsIcon) -> u32 {
    match icon {
        FilesOpsIcon::Markdown => MARKDOWN_COLOR,
        FilesOpsIcon::Readme => README_COLOR,
        FilesOpsIcon::Txt => TXT_COLOR,
        FilesOpsIcon::Tex => TEX_COLOR,
        FilesOpsIcon::Pdf => PDF_COLOR,
        FilesOpsIcon::Rst => RST_COLOR,
        FilesOpsIcon::License => LICENSE_COLOR,
        FilesOpsIcon::Changelog => CHANGELOG_COLOR,
        FilesOpsIcon::Shell => SHELL_COLOR,
        FilesOpsIcon::Docker => DOCKER_COLOR,
        FilesOpsIcon::Build => BUILD_COLOR,
        FilesOpsIcon::Terraform => TERRAFORM_COLOR,
        FilesOpsIcon::Nix => NIX_COLOR,
        FilesOpsIcon::Ci => CI_COLOR,
        FilesOpsIcon::Git => GIT_COLOR,
        FilesOpsIcon::Image => IMAGE_COLOR,
        FilesOpsIcon::SvgFile => SVG_FILE_COLOR,
        FilesOpsIcon::Video => VIDEO_COLOR,
        FilesOpsIcon::Audio => AUDIO_COLOR,
        FilesOpsIcon::Font => FONT_COLOR,
        FilesOpsIcon::Archive => ARCHIVE_COLOR,
        FilesOpsIcon::Binary => BINARY_COLOR,
        FilesOpsIcon::Key => KEY_COLOR,
    }
}

pub fn files_ops_svg_path(icon: FilesOpsIcon) -> &'static str {
    match icon {
        FilesOpsIcon::Markdown => "icons/md.svg",
        FilesOpsIcon::Readme => "icons/readme.svg",
        FilesOpsIcon::Txt => "icons/txt.svg",
        FilesOpsIcon::Tex => "icons/tex.svg",
        FilesOpsIcon::Pdf => "icons/pdf.svg",
        FilesOpsIcon::Rst => "icons/rst.svg",
        FilesOpsIcon::License => "icons/license.svg",
        FilesOpsIcon::Changelog => "icons/changelog.svg",
        FilesOpsIcon::Shell => "icons/sh.svg",
        FilesOpsIcon::Docker => "icons/docker.svg",
        FilesOpsIcon::Build => "icons/makefile.svg",
        FilesOpsIcon::Terraform => "icons/tf.svg",
        FilesOpsIcon::Nix => "icons/nix.svg",
        FilesOpsIcon::Ci => "icons/ci.svg",
        FilesOpsIcon::Git => "icons/git.svg",
        FilesOpsIcon::Image => "icons/png.svg",
        FilesOpsIcon::SvgFile => "icons/svg.svg",
        FilesOpsIcon::Video => "icons/mp4.svg",
        FilesOpsIcon::Audio => "icons/mp3.svg",
        FilesOpsIcon::Font => "icons/ttf.svg",
        FilesOpsIcon::Archive => "icons/zip.svg",
        FilesOpsIcon::Binary => "icons/bin.svg",
        FilesOpsIcon::Key => "icons/pem.svg",
    }
}
