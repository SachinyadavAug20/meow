//! Tier 1 (exact filename) and Tier 2 (compound / prefix) matchers used by
//! [`crate::icons::registry::resolve_file_icon`].

use crate::icons::FileIconSpec;
use crate::icons::svg_code::PHP_COLOR;
use crate::icons::svg_code::{LangIcon, RUBY_COLOR, lang_svg_path};
use crate::icons::svg_files_ops::{
    ARCHIVE_COLOR, BUILD_COLOR, CHANGELOG_COLOR, CI_COLOR, DOCKER_COLOR, GIT_COLOR, LICENSE_COLOR,
    MARKDOWN_COLOR, NIX_COLOR, README_COLOR, TXT_COLOR,
};
use crate::icons::svg_files_ops::{FilesOpsIcon, files_ops_svg_path};
use crate::icons::svg_web_data::{
    CARGO_TOML_COLOR, ENV_COLOR, INI_COLOR, JS_COLOR, LOCK_COLOR, PACKAGE_JSON_COLOR,
    TAILWIND_COLOR, TOML_COLOR, TS_COLOR, TS_DOT_DTS_COLOR, TSCONFIG_COLOR, TSX_COLOR, XML_COLOR,
};
use crate::icons::svg_web_data::{WebDataIcon, web_data_svg_path};

/// Build a `FileIconSpec` from a path key + color.
fn file_spec(path: &'static str, color: u32) -> FileIconSpec {
    FileIconSpec { path, color }
}

// -----------------------------------------------------------------------------
// Tier 1: exact filename matches.
// -----------------------------------------------------------------------------

pub fn exact_filename_match(lower: &str) -> Option<FileIconSpec> {
    match lower {
        "cargo.toml" => Some(file_spec(
            web_data_svg_path(WebDataIcon::CargoToml),
            CARGO_TOML_COLOR,
        )),
        "cargo.lock" => Some(file_spec(web_data_svg_path(WebDataIcon::Lock), LOCK_COLOR)),
        "package.json" => Some(file_spec(
            web_data_svg_path(WebDataIcon::Json),
            PACKAGE_JSON_COLOR,
        )),
        "package-lock.json" => Some(file_spec(web_data_svg_path(WebDataIcon::Lock), LOCK_COLOR)),
        "pnpm-lock.yaml" => Some(file_spec(web_data_svg_path(WebDataIcon::Lock), LOCK_COLOR)),
        "yarn.lock" => Some(file_spec(web_data_svg_path(WebDataIcon::Lock), LOCK_COLOR)),
        "bun.lockb" => Some(file_spec(web_data_svg_path(WebDataIcon::Lock), LOCK_COLOR)),
        "go.mod" => Some(file_spec(web_data_svg_path(WebDataIcon::Toml), TOML_COLOR)),
        "go.sum" => Some(file_spec(web_data_svg_path(WebDataIcon::Lock), LOCK_COLOR)),
        "pyproject.toml" => Some(file_spec(web_data_svg_path(WebDataIcon::Toml), TOML_COLOR)),
        "requirements.txt" => Some(file_spec(files_ops_svg_path(FilesOpsIcon::Txt), TXT_COLOR)),
        "gemfile" => Some(file_spec(lang_svg_path(LangIcon::Ruby), RUBY_COLOR)),
        "rakefile" => Some(file_spec(lang_svg_path(LangIcon::Ruby), RUBY_COLOR)),
        "pom.xml" => Some(file_spec(web_data_svg_path(WebDataIcon::Xml), XML_COLOR)),
        "build.gradle" => Some(file_spec(
            files_ops_svg_path(FilesOpsIcon::Build),
            BUILD_COLOR,
        )),
        "build.gradle.kts" => Some(file_spec(
            files_ops_svg_path(FilesOpsIcon::Build),
            BUILD_COLOR,
        )),
        "vagrantfile" => Some(file_spec(files_ops_svg_path(FilesOpsIcon::Ci), CI_COLOR)),
        "jenkinsfile" => Some(file_spec(files_ops_svg_path(FilesOpsIcon::Ci), CI_COLOR)),
        "dockerfile" => Some(file_spec(
            files_ops_svg_path(FilesOpsIcon::Docker),
            DOCKER_COLOR,
        )),
        "makefile" => Some(file_spec(
            files_ops_svg_path(FilesOpsIcon::Build),
            BUILD_COLOR,
        )),
        "gnumakefile" => Some(file_spec(
            files_ops_svg_path(FilesOpsIcon::Build),
            BUILD_COLOR,
        )),
        "justfile" => Some(file_spec(
            files_ops_svg_path(FilesOpsIcon::Build),
            BUILD_COLOR,
        )),
        "cmakelists.txt" => Some(file_spec(
            files_ops_svg_path(FilesOpsIcon::Build),
            BUILD_COLOR,
        )),
        "readme.md" => Some(file_spec(
            files_ops_svg_path(FilesOpsIcon::Readme),
            README_COLOR,
        )),
        "readme" => Some(file_spec(
            files_ops_svg_path(FilesOpsIcon::Markdown),
            MARKDOWN_COLOR,
        )),
        "changelog.md" => Some(file_spec(
            files_ops_svg_path(FilesOpsIcon::Changelog),
            CHANGELOG_COLOR,
        )),
        "contributing.md" => Some(file_spec(
            files_ops_svg_path(FilesOpsIcon::Changelog),
            CHANGELOG_COLOR,
        )),
        "license" => Some(file_spec(
            files_ops_svg_path(FilesOpsIcon::License),
            LICENSE_COLOR,
        )),
        "copying" => Some(file_spec(
            files_ops_svg_path(FilesOpsIcon::License),
            LICENSE_COLOR,
        )),
        ".gitignore" => Some(file_spec(files_ops_svg_path(FilesOpsIcon::Git), GIT_COLOR)),
        ".gitattributes" => Some(file_spec(files_ops_svg_path(FilesOpsIcon::Git), GIT_COLOR)),
        ".gitmodules" => Some(file_spec(files_ops_svg_path(FilesOpsIcon::Git), GIT_COLOR)),
        ".editorconfig" => Some(file_spec(web_data_svg_path(WebDataIcon::Ini), INI_COLOR)),
        ".env" => Some(file_spec(web_data_svg_path(WebDataIcon::Env), ENV_COLOR)),
        ".npmrc" => Some(file_spec(web_data_svg_path(WebDataIcon::Ini), INI_COLOR)),
        ".nvmrc" => Some(file_spec(web_data_svg_path(WebDataIcon::Ini), INI_COLOR)),
        ".prettierrc" => Some(file_spec(web_data_svg_path(WebDataIcon::Ini), INI_COLOR)),
        ".eslintrc" => Some(file_spec(web_data_svg_path(WebDataIcon::Ini), INI_COLOR)),
        "tsconfig.json" => Some(file_spec(
            web_data_svg_path(WebDataIcon::Json),
            TSCONFIG_COLOR,
        )),
        "flake.nix" => Some(file_spec(files_ops_svg_path(FilesOpsIcon::Nix), NIX_COLOR)),
        "flake.lock" => Some(file_spec(web_data_svg_path(WebDataIcon::Lock), LOCK_COLOR)),
        "compose.yaml" => Some(file_spec(
            files_ops_svg_path(FilesOpsIcon::Docker),
            DOCKER_COLOR,
        )),
        "docker-compose.yml" | "docker-compose.yaml" => Some(file_spec(
            files_ops_svg_path(FilesOpsIcon::Docker),
            DOCKER_COLOR,
        )),
        ".gitkeep" => Some(file_spec(files_ops_svg_path(FilesOpsIcon::Git), GIT_COLOR)),
        _ => None,
    }
}

// -----------------------------------------------------------------------------
// Tier 2: compound / multi-dot / prefix matches.
// -----------------------------------------------------------------------------

pub fn compound_match(lower: &str) -> Option<FileIconSpec> {
    if lower.ends_with(".d.ts") {
        return Some(file_spec(
            web_data_svg_path(WebDataIcon::TsDotDts),
            TS_DOT_DTS_COLOR,
        ));
    }
    if lower.ends_with(".test.ts") || lower.ends_with(".spec.ts") {
        return Some(file_spec(web_data_svg_path(WebDataIcon::Ts), TS_COLOR));
    }
    if lower.ends_with(".test.tsx") || lower.ends_with(".spec.tsx") {
        return Some(file_spec(web_data_svg_path(WebDataIcon::Tsx), TSX_COLOR));
    }
    if lower.ends_with(".test.js") || lower.ends_with(".spec.js") {
        return Some(file_spec(web_data_svg_path(WebDataIcon::Js), JS_COLOR));
    }
    if lower.ends_with(".stories.tsx") {
        return Some(file_spec(web_data_svg_path(WebDataIcon::Tsx), TSX_COLOR));
    }
    if lower.starts_with("tailwind.config.") {
        return Some(file_spec(
            web_data_svg_path(WebDataIcon::Tailwind),
            TAILWIND_COLOR,
        ));
    }
    if lower.ends_with(".config.ts")
        || lower.ends_with(".config.js")
        || lower.ends_with(".config.mjs")
    {
        return Some(file_spec(web_data_svg_path(WebDataIcon::Ts), TS_COLOR));
    }
    if lower.ends_with(".blade.php") {
        return Some(file_spec(web_data_svg_path(WebDataIcon::Php), PHP_COLOR));
    }
    if lower.ends_with(".tar.gz") || lower.ends_with(".tar.xz") || lower.ends_with(".tar.zst") {
        return Some(file_spec(
            files_ops_svg_path(FilesOpsIcon::Archive),
            ARCHIVE_COLOR,
        ));
    }
    if lower.starts_with("docker-compose") {
        return Some(file_spec(
            files_ops_svg_path(FilesOpsIcon::Docker),
            DOCKER_COLOR,
        ));
    }
    if lower.starts_with("readme.") {
        return Some(file_spec(
            files_ops_svg_path(FilesOpsIcon::Readme),
            README_COLOR,
        ));
    }
    if lower.starts_with("license.") {
        return Some(file_spec(
            files_ops_svg_path(FilesOpsIcon::License),
            LICENSE_COLOR,
        ));
    }
    if lower.starts_with("changelog.") {
        return Some(file_spec(
            files_ops_svg_path(FilesOpsIcon::Changelog),
            CHANGELOG_COLOR,
        ));
    }
    if lower.starts_with("vite.config.") {
        return Some(file_spec(web_data_svg_path(WebDataIcon::Ts), TS_COLOR));
    }
    if lower.starts_with("next.config.") {
        return Some(file_spec(web_data_svg_path(WebDataIcon::Ts), TS_COLOR));
    }
    if lower.ends_with(".env.") || lower.starts_with(".env.") {
        return Some(file_spec(web_data_svg_path(WebDataIcon::Env), ENV_COLOR));
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exact_filename_matches() {
        assert_eq!(
            exact_filename_match("cargo.toml").unwrap().color,
            CARGO_TOML_COLOR
        );
        assert_eq!(
            exact_filename_match("package.json").unwrap().color,
            PACKAGE_JSON_COLOR
        );
        assert_eq!(
            exact_filename_match("readme.md").unwrap().color,
            README_COLOR
        );
        assert_eq!(
            exact_filename_match("license").unwrap().color,
            LICENSE_COLOR
        );
        assert_eq!(exact_filename_match(".gitignore").unwrap().color, GIT_COLOR);
    }

    #[test]
    fn compound_matches() {
        assert_eq!(
            compound_match("index.d.ts").unwrap().color,
            TS_DOT_DTS_COLOR
        );
        assert_eq!(compound_match("foo.test.ts").unwrap().color, TS_COLOR);
        assert_eq!(compound_match("foo.spec.tsx").unwrap().color, TSX_COLOR);
        assert_eq!(compound_match("vite.config.ts").unwrap().color, TS_COLOR);
        assert_eq!(
            compound_match("docker-compose.yml").unwrap().color,
            DOCKER_COLOR
        );
        assert_eq!(
            compound_match("archive.tar.gz").unwrap().color,
            ARCHIVE_COLOR
        );
        assert_eq!(compound_match(".env.local").unwrap().color, ENV_COLOR);
    }
}
