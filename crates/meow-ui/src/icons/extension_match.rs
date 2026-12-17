//! Tier 3: single extension matches.

use crate::icons::FileIconSpec;
use crate::icons::svg_code::{
    ASM_COLOR, C_COLOR, CPP_COLOR, CS_COLOR, DART_COLOR, ELIXIR_COLOR, ELM_COLOR, ERLANG_COLOR,
    FS_COLOR, GO_COLOR, HS_COLOR, IPYNB_COLOR, JAVA_COLOR, JL_COLOR, KOTLIN_COLOR, LUA_COLOR,
    MATLAB_COLOR, ML_COLOR, NIM_COLOR, OBJC_COLOR, ODIN_COLOR, PERL_COLOR, PHP_COLOR, PYTHON_COLOR,
    R_COLOR, RUBY_COLOR, RUST_COLOR, SCALA_COLOR, SOLIDITY_COLOR, SWIFT_COLOR, V_COLOR, WASM_COLOR,
    ZIG_COLOR,
};
use crate::icons::svg_code::{LangIcon, lang_svg_path};
use crate::icons::svg_files_ops::{
    ARCHIVE_COLOR, AUDIO_COLOR, BINARY_COLOR, FONT_COLOR, FilesOpsIcon, IMAGE_COLOR, KEY_COLOR,
    MARKDOWN_COLOR, NIX_COLOR, PDF_COLOR, RST_COLOR, SHELL_COLOR, SVG_FILE_COLOR, TERRAFORM_COLOR,
    TEX_COLOR, TXT_COLOR, VIDEO_COLOR, files_ops_svg_path,
};
use crate::icons::svg_web_data::{
    ASTRO_COLOR, CSS_COLOR, CSV_COLOR, ENV_COLOR, GRAPHQL_COLOR, HTML_COLOR, INI_COLOR, JS_COLOR,
    JSON_COLOR, JSX_COLOR, LOCK_COLOR, PRISMA_COLOR, PROTO_COLOR, SCSS_COLOR, SQL_COLOR,
    SQLITE_COLOR, SVELTE_COLOR, TOML_COLOR, TS_COLOR, TSX_COLOR, VUE_COLOR, WebDataIcon, XML_COLOR,
    YAML_COLOR, web_data_svg_path,
};

/// Build a `FileIconSpec` from a path key + color.
fn file_spec(path: &'static str, color: u32) -> FileIconSpec {
    FileIconSpec { path, color }
}

pub fn extension_match(ext: &str) -> Option<FileIconSpec> {
    match ext {
        "rs" => Some(file_spec(lang_svg_path(LangIcon::Rust), RUST_COLOR)),
        "c" => Some(file_spec(lang_svg_path(LangIcon::C), C_COLOR)),
        "h" => Some(file_spec(lang_svg_path(LangIcon::CH), C_COLOR)),
        "cpp" | "cc" | "cxx" | "c++" => Some(file_spec(lang_svg_path(LangIcon::Cpp), CPP_COLOR)),
        "hpp" | "hh" | "hxx" | "ipp" => Some(file_spec(lang_svg_path(LangIcon::Cpp), CPP_COLOR)),
        "go" => Some(file_spec(lang_svg_path(LangIcon::Go), GO_COLOR)),
        "zig" => Some(file_spec(lang_svg_path(LangIcon::Zig), ZIG_COLOR)),
        "swift" => Some(file_spec(lang_svg_path(LangIcon::Swift), SWIFT_COLOR)),
        "cs" => Some(file_spec(lang_svg_path(LangIcon::Cs), CS_COLOR)),
        "fs" | "fsx" | "fsi" => Some(file_spec(lang_svg_path(LangIcon::Fs), FS_COLOR)),
        "java" => Some(file_spec(lang_svg_path(LangIcon::Java), JAVA_COLOR)),
        "jar" | "class" => Some(file_spec(
            files_ops_svg_path(FilesOpsIcon::Binary),
            BINARY_COLOR,
        )),
        "kt" | "kts" => Some(file_spec(lang_svg_path(LangIcon::Kotlin), KOTLIN_COLOR)),
        "scala" | "sc" => Some(file_spec(lang_svg_path(LangIcon::Scala), SCALA_COLOR)),
        "dart" => Some(file_spec(lang_svg_path(LangIcon::Dart), DART_COLOR)),
        "wasm" | "wat" => Some(file_spec(lang_svg_path(LangIcon::Wasm), WASM_COLOR)),
        "asm" | "s" => Some(file_spec(lang_svg_path(LangIcon::Asm), ASM_COLOR)),
        "nasm" => Some(file_spec(lang_svg_path(LangIcon::Asm), ASM_COLOR)),
        "nim" | "nims" => Some(file_spec(lang_svg_path(LangIcon::Nim), NIM_COLOR)),
        "v" => Some(file_spec(lang_svg_path(LangIcon::V), V_COLOR)),
        "odin" => Some(file_spec(lang_svg_path(LangIcon::Odin), ODIN_COLOR)),
        "m" | "mm" => Some(file_spec(lang_svg_path(LangIcon::ObjC), OBJC_COLOR)),
        "py" => Some(file_spec(lang_svg_path(LangIcon::Python), PYTHON_COLOR)),
        "pyi" | "pyw" => Some(file_spec(lang_svg_path(LangIcon::Python), PYTHON_COLOR)),
        "ipynb" => Some(file_spec(lang_svg_path(LangIcon::Ipynb), IPYNB_COLOR)),
        "rb" | "erb" | "gemspec" => Some(file_spec(lang_svg_path(LangIcon::Ruby), RUBY_COLOR)),
        "php" => Some(file_spec(web_data_svg_path(WebDataIcon::Php), PHP_COLOR)),
        "lua" => Some(file_spec(lang_svg_path(LangIcon::Lua), LUA_COLOR)),
        "ex" | "exs" | "eex" | "heex" => {
            Some(file_spec(lang_svg_path(LangIcon::Elixir), ELIXIR_COLOR))
        }
        "erl" | "hrl" => Some(file_spec(lang_svg_path(LangIcon::Erlang), ERLANG_COLOR)),
        "hs" | "lhs" => Some(file_spec(lang_svg_path(LangIcon::Hs), HS_COLOR)),
        "ml" | "mli" => Some(file_spec(lang_svg_path(LangIcon::Ml), ML_COLOR)),
        "elm" => Some(file_spec(lang_svg_path(LangIcon::Elm), ELM_COLOR)),
        "jl" => Some(file_spec(lang_svg_path(LangIcon::Jl), JL_COLOR)),
        "r" | "rmd" => Some(file_spec(lang_svg_path(LangIcon::R), R_COLOR)),
        "mat" => Some(file_spec(lang_svg_path(LangIcon::Matlab), MATLAB_COLOR)),
        "sol" => Some(file_spec(lang_svg_path(LangIcon::Solidity), SOLIDITY_COLOR)),
        "pl" | "pm" => Some(file_spec(lang_svg_path(LangIcon::Perl), PERL_COLOR)),
        "js" => Some(file_spec(web_data_svg_path(WebDataIcon::Js), JS_COLOR)),
        "mjs" | "cjs" => Some(file_spec(web_data_svg_path(WebDataIcon::Js), JS_COLOR)),
        "ts" => Some(file_spec(web_data_svg_path(WebDataIcon::Ts), TS_COLOR)),
        "mts" | "cts" => Some(file_spec(web_data_svg_path(WebDataIcon::Ts), TS_COLOR)),
        "jsx" => Some(file_spec(web_data_svg_path(WebDataIcon::Jsx), JSX_COLOR)),
        "tsx" => Some(file_spec(web_data_svg_path(WebDataIcon::Tsx), TSX_COLOR)),
        "vue" => Some(file_spec(web_data_svg_path(WebDataIcon::Vue), VUE_COLOR)),
        "svelte" => Some(file_spec(
            web_data_svg_path(WebDataIcon::Svelte),
            SVELTE_COLOR,
        )),
        "astro" => Some(file_spec(
            web_data_svg_path(WebDataIcon::Astro),
            ASTRO_COLOR,
        )),
        "html" | "htm" | "ejs" | "hbs" | "pug" | "twig" | "njk" => {
            Some(file_spec(web_data_svg_path(WebDataIcon::Html), HTML_COLOR))
        }
        "css" => Some(file_spec(web_data_svg_path(WebDataIcon::Css), CSS_COLOR)),
        "scss" | "sass" | "less" | "styl" => {
            Some(file_spec(web_data_svg_path(WebDataIcon::Scss), SCSS_COLOR))
        }
        "prisma" => Some(file_spec(
            web_data_svg_path(WebDataIcon::Prisma),
            PRISMA_COLOR,
        )),
        "sql" | "psql" | "mysql" => Some(file_spec(web_data_svg_path(WebDataIcon::Sql), SQL_COLOR)),
        "sqlite" | "sqlite3" | "db" => Some(file_spec(
            web_data_svg_path(WebDataIcon::Sqlite),
            SQLITE_COLOR,
        )),
        "graphql" | "gql" => Some(file_spec(
            web_data_svg_path(WebDataIcon::Graphql),
            GRAPHQL_COLOR,
        )),
        "proto" | "avro" | "thrift" => Some(file_spec(
            web_data_svg_path(WebDataIcon::Proto),
            PROTO_COLOR,
        )),
        "json" | "jsonc" | "json5" => {
            Some(file_spec(web_data_svg_path(WebDataIcon::Json), JSON_COLOR))
        }
        "toml" => Some(file_spec(web_data_svg_path(WebDataIcon::Toml), TOML_COLOR)),
        "yaml" | "yml" => Some(file_spec(web_data_svg_path(WebDataIcon::Yaml), YAML_COLOR)),
        "xml" | "xsd" | "xsl" | "xslt" | "plist" | "xaml" | "csproj" | "vbproj" => {
            Some(file_spec(web_data_svg_path(WebDataIcon::Xml), XML_COLOR))
        }
        "env" => Some(file_spec(web_data_svg_path(WebDataIcon::Env), ENV_COLOR)),
        "ini" | "cfg" | "conf" | "properties" => {
            Some(file_spec(web_data_svg_path(WebDataIcon::Ini), INI_COLOR))
        }
        "csv" | "tsv" => Some(file_spec(web_data_svg_path(WebDataIcon::Csv), CSV_COLOR)),
        "lock" => Some(file_spec(web_data_svg_path(WebDataIcon::Lock), LOCK_COLOR)),
        "md" | "markdown" | "mdx" => Some(file_spec(
            files_ops_svg_path(FilesOpsIcon::Markdown),
            MARKDOWN_COLOR,
        )),
        "txt" | "log" | "text" => Some(file_spec(files_ops_svg_path(FilesOpsIcon::Txt), TXT_COLOR)),
        "tex" | "sty" | "cls" | "bib" => {
            Some(file_spec(files_ops_svg_path(FilesOpsIcon::Tex), TEX_COLOR))
        }
        "pdf" => Some(file_spec(files_ops_svg_path(FilesOpsIcon::Pdf), PDF_COLOR)),
        "rst" | "org" | "adoc" => Some(file_spec(files_ops_svg_path(FilesOpsIcon::Rst), RST_COLOR)),
        "sh" | "bash" | "zsh" | "fish" | "ksh" | "csh" | "ps1" | "bat" | "cmd" | "nu" => Some(
            file_spec(files_ops_svg_path(FilesOpsIcon::Shell), SHELL_COLOR),
        ),
        "tf" | "tfvars" | "hcl" => Some(file_spec(
            files_ops_svg_path(FilesOpsIcon::Terraform),
            TERRAFORM_COLOR,
        )),
        "nix" => Some(file_spec(files_ops_svg_path(FilesOpsIcon::Nix), NIX_COLOR)),
        "png" | "jpg" | "jpeg" | "webp" | "gif" | "bmp" | "ico" | "avif" | "tiff" | "psd"
        | "heic" => Some(file_spec(
            files_ops_svg_path(FilesOpsIcon::Image),
            IMAGE_COLOR,
        )),
        "svg" | "eps" | "ai" | "fig" => Some(file_spec(
            files_ops_svg_path(FilesOpsIcon::SvgFile),
            SVG_FILE_COLOR,
        )),
        "mp4" | "mov" | "webm" | "mkv" | "avi" | "flv" | "m4v" => Some(file_spec(
            files_ops_svg_path(FilesOpsIcon::Video),
            VIDEO_COLOR,
        )),
        "mp3" | "wav" | "ogg" | "flac" | "aac" | "m4a" | "opus" => Some(file_spec(
            files_ops_svg_path(FilesOpsIcon::Audio),
            AUDIO_COLOR,
        )),
        "ttf" | "otf" | "woff" | "woff2" | "eot" => Some(file_spec(
            files_ops_svg_path(FilesOpsIcon::Font),
            FONT_COLOR,
        )),
        "zip" | "tar" | "gz" | "tgz" | "xz" | "bz2" | "7z" | "rar" | "zst" => Some(file_spec(
            files_ops_svg_path(FilesOpsIcon::Archive),
            ARCHIVE_COLOR,
        )),
        "bin" | "exe" | "out" | "elf" | "so" | "dll" | "dylib" | "o" | "a" | "rlib" | "dmg"
        | "deb" | "rpm" => Some(file_spec(
            files_ops_svg_path(FilesOpsIcon::Binary),
            BINARY_COLOR,
        )),
        "pem" | "key" | "crt" | "cer" | "pub" | "p12" | "jks" => {
            Some(file_spec(files_ops_svg_path(FilesOpsIcon::Key), KEY_COLOR))
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extension_matches() {
        assert_eq!(extension_match("rs").unwrap().color, RUST_COLOR);
        assert_eq!(extension_match("go").unwrap().color, GO_COLOR);
        assert_eq!(extension_match("ts").unwrap().color, TS_COLOR);
        assert_eq!(extension_match("css").unwrap().color, CSS_COLOR);
        assert_eq!(extension_match("prisma").unwrap().color, PRISMA_COLOR);
        assert_eq!(extension_match("png").unwrap().color, IMAGE_COLOR);
        assert_eq!(extension_match("ttf").unwrap().color, FONT_COLOR);
        assert_eq!(extension_match("zip").unwrap().color, ARCHIVE_COLOR);
        assert_eq!(extension_match("pem").unwrap().color, KEY_COLOR);
    }
}
