//! Web / data spec + render for the 3.3 - 3.5 categories.
//! All `*_SVG` / `*_COLOR` constants live in `svg_web_data_glyphs` and are
//! re-exported here (PHP is shared via `svg_code`).

pub use super::svg_web_data_glyphs::*;
pub use crate::icons::svg_code::{PHP_COLOR, PHP_SVG};

// -----------------------------------------------------------------------------
// Language spec + render.
// -----------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WebDataIcon {
    Js,
    Ts,
    TsDotDts,
    Jsx,
    Tsx,
    Vue,
    Svelte,
    Astro,
    Html,
    Css,
    Scss,
    Tailwind,
    Prisma,
    Sql,
    Sqlite,
    Graphql,
    Proto,
    Json,
    Toml,
    CargoToml,
    Yaml,
    Xml,
    Env,
    Ini,
    Csv,
    Lock,
    Php,
}

pub fn web_data_svg(icon: WebDataIcon) -> &'static str {
    match icon {
        WebDataIcon::Js => JS_SVG,
        WebDataIcon::Ts => TS_SVG,
        WebDataIcon::TsDotDts => TS_DOT_DTS_SVG,
        WebDataIcon::Jsx => JSX_SVG,
        WebDataIcon::Tsx => TSX_SVG,
        WebDataIcon::Vue => VUE_SVG,
        WebDataIcon::Svelte => SVELTE_SVG,
        WebDataIcon::Astro => ASTRO_SVG,
        WebDataIcon::Html => HTML_SVG,
        WebDataIcon::Css => CSS_SVG,
        WebDataIcon::Scss => SCSS_SVG,
        WebDataIcon::Tailwind => TAILWIND_SVG,
        WebDataIcon::Prisma => PRISMA_SVG,
        WebDataIcon::Sql => SQL_SVG,
        WebDataIcon::Sqlite => SQLITE_SVG,
        WebDataIcon::Graphql => GRAPHQL_SVG,
        WebDataIcon::Proto => PROTO_SVG,
        WebDataIcon::Json => JSON_SVG,
        WebDataIcon::Toml => TOML_SVG,
        WebDataIcon::CargoToml => CARGO_TOML_SVG,
        WebDataIcon::Yaml => YAML_SVG,
        WebDataIcon::Xml => XML_SVG,
        WebDataIcon::Env => ENV_SVG,
        WebDataIcon::Ini => INI_SVG,
        WebDataIcon::Csv => CSV_SVG,
        WebDataIcon::Lock => LOCK_SVG,
        WebDataIcon::Php => PHP_SVG,
    }
}

pub fn web_data_color(icon: WebDataIcon) -> u32 {
    match icon {
        WebDataIcon::Js => JS_COLOR,
        WebDataIcon::Ts => TS_COLOR,
        WebDataIcon::TsDotDts => TS_DOT_DTS_COLOR,
        WebDataIcon::Jsx => JSX_COLOR,
        WebDataIcon::Tsx => TSX_COLOR,
        WebDataIcon::Vue => VUE_COLOR,
        WebDataIcon::Svelte => SVELTE_COLOR,
        WebDataIcon::Astro => ASTRO_COLOR,
        WebDataIcon::Html => HTML_COLOR,
        WebDataIcon::Css => CSS_COLOR,
        WebDataIcon::Scss => SCSS_COLOR,
        WebDataIcon::Tailwind => TAILWIND_COLOR,
        WebDataIcon::Prisma => PRISMA_COLOR,
        WebDataIcon::Sql => SQL_COLOR,
        WebDataIcon::Sqlite => SQLITE_COLOR,
        WebDataIcon::Graphql => GRAPHQL_COLOR,
        WebDataIcon::Proto => PROTO_COLOR,
        WebDataIcon::Json => JSON_COLOR,
        WebDataIcon::Toml => TOML_COLOR,
        WebDataIcon::CargoToml => CARGO_TOML_COLOR,
        WebDataIcon::Yaml => YAML_COLOR,
        WebDataIcon::Xml => XML_COLOR,
        WebDataIcon::Env => ENV_COLOR,
        WebDataIcon::Ini => INI_COLOR,
        WebDataIcon::Csv => CSV_COLOR,
        WebDataIcon::Lock => LOCK_COLOR,
        WebDataIcon::Php => PHP_COLOR,
    }
}

pub fn web_data_svg_path(icon: WebDataIcon) -> &'static str {
    match icon {
        WebDataIcon::Js => "icons/js.svg",
        WebDataIcon::Ts => "icons/ts.svg",
        WebDataIcon::TsDotDts => "icons/dts.svg",
        WebDataIcon::Jsx => "icons/jsx.svg",
        WebDataIcon::Tsx => "icons/tsx.svg",
        WebDataIcon::Vue => "icons/vue.svg",
        WebDataIcon::Svelte => "icons/svelte.svg",
        WebDataIcon::Astro => "icons/astro.svg",
        WebDataIcon::Html => "icons/html.svg",
        WebDataIcon::Css => "icons/css.svg",
        WebDataIcon::Scss => "icons/scss.svg",
        WebDataIcon::Tailwind => "icons/tailwind.svg",
        WebDataIcon::Prisma => "icons/prisma.svg",
        WebDataIcon::Sql => "icons/sql.svg",
        WebDataIcon::Sqlite => "icons/sqlite.svg",
        WebDataIcon::Graphql => "icons/graphql.svg",
        WebDataIcon::Proto => "icons/proto.svg",
        WebDataIcon::Json => "icons/json.svg",
        WebDataIcon::Toml => "icons/toml.svg",
        WebDataIcon::CargoToml => "icons/cargo.toml.svg",
        WebDataIcon::Yaml => "icons/yaml.svg",
        WebDataIcon::Xml => "icons/xml.svg",
        WebDataIcon::Env => "icons/env.svg",
        WebDataIcon::Ini => "icons/ini.svg",
        WebDataIcon::Csv => "icons/csv.svg",
        WebDataIcon::Lock => "icons/lock.svg",
        WebDataIcon::Php => "icons/php.svg",
    }
}
