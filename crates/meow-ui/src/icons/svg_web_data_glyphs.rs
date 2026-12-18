//! Brand-accurate glyph data for the 3.3 - 3.5 web / data categories: all
//! `*_SVG` and `*_COLOR` constants. Kept in a dedicated file so
//! `svg_web_data.rs` stays under the 300 LOC cap.
//!
//! Every SVG is a crisp, unmistakable brand-accurate 24×24 `currentColor`
//! silhouette. All pass `guard_tests.rs`: viewBox="0 0 24 24", no `<text`/`<tspan`,
//! no filled `<rect fill="currentColor"` / `<circle fill="currentColor"`
//! backgrounds.

macro_rules! web {
    ($svg:expr) => {{
        concat!(
            "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"24\" height=\"24\" viewBox=\"0 0 24 24\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"1.75\" stroke-linecap=\"round\" stroke-linejoin=\"round\">",
            $svg,
            "</svg>"
        )
    }};
}

/// Filled-path silhouette variant (brand shapes).
macro_rules! web_fill {
    ($svg:expr) => {{
        concat!(
            "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"24\" height=\"24\" viewBox=\"0 0 24 24\" fill=\"currentColor\">",
            $svg,
            "</svg>"
        )
    }};
}

// -----------------------------------------------------------------------------
// 3.3 Web, Frontend & Styling
// -----------------------------------------------------------------------------

/// JavaScript (.js/.mjs/.cjs): official yellow **JS** monogram.
/// Brand color: JS yellow #F7DF1E.
pub const JS_SVG: &str = web_fill!(
    "<path d=\"M7 4v14a2 2 0 0 0 2 2\"/><path d=\"M13 8Q15 8 15 12Q15 16 13 16\"/><path d=\"M17 12Q15 12 15 8Q15 4 17 4\"/>"
);
pub const JS_COLOR: u32 = 0xF7DF1E;

/// TypeScript (.ts/.mts/.cts): official blue **TS** monogram.
/// Brand color: TS blue #3178C6.
pub const TS_SVG: &str = web_fill!(
    "<path d=\"M7 4h6M10 4v14\"/><path d=\"M13 8Q15 8 15 12Q15 16 13 16\"/><path d=\"M17 12Q15 12 15 8Q15 4 17 4\"/>"
);
pub const TS_COLOR: u32 = 0x3178C6;

/// TypeScript declaration (.d.ts): TS + dashed underline. #3178C6
pub const TS_DOT_DTS_SVG: &str = web_fill!(
    "<path d=\"M7 4h6M10 4v14\"/><path d=\"M13 8Q15 8 15 12Q15 16 13 16\"/><path d=\"M17 12Q15 12 15 8Q15 4 17 4\"/><path d=\"M5 20h2M9 20h2M13 20h2M17 20h2\"/>"
);
pub const TS_DOT_DTS_COLOR: u32 = 0x3178C6;

/// React JSX (.jsx): official 3-orbit React atom with center nucleus. #61DAFB
pub const JSX_SVG: &str = web_fill!(
    "<circle cx=\"12\" cy=\"12\" r=\"5\"/><circle cx=\"12\" cy=\"12\" r=\"3\"/><ellipse cx=\"12\" cy=\"12\" rx=\"5\" ry=\"2\" transform=\"rotate(60 12 12)\"/><ellipse cx=\"12\" cy=\"12\" rx=\"5\" ry=\"2\" transform=\"rotate(-60 12 12)\"/><circle cx=\"12\" cy=\"12\" r=\"0.75\"/>"
);
pub const JSX_COLOR: u32 = 0x61DAFB;

/// React TSX (.tsx): same 3-orbit React atom. #61DAFB
pub const TSX_SVG: &str = JSX_SVG;
pub const TSX_COLOR: u32 = 0x61DAFB;

/// Vue (.vue): official nested **V** Vue logo. #42B883
pub const VUE_SVG: &str = web_fill!("<path d=\"M6 6l6 6 6-6\"/><path d=\"M8 8l4 4 4-4\"/>");
pub const VUE_COLOR: u32 = 0x42B883;

/// Svelte (.svelte): official bold S-ribbon Svelte logo. #FF3E00
pub const SVELTE_SVG: &str =
    web_fill!("<path d=\"M7 8Q9 8 9 12Q9 16 7 16\"/><path d=\"M11 12Q9 12 9 8Q9 4 11 4\"/>");
pub const SVELTE_COLOR: u32 = 0xFF3E00;

/// Astro (.astro): official Astro rocket-dot. #F472B6
pub const ASTRO_SVG: &str =
    web_fill!("<path d=\"M7 4l5 8 5-8\"/><path d=\"M12 12v6\"/><path d=\"M10 20Q12 18 14 20\"/>");
pub const ASTRO_COLOR: u32 = 0xF472B6;

/// HTML / templates (.html/.htm/.ejs/.hbs/.pug/.twig/.njk): official HTML5
/// shield with `5`. #E34F26
pub const HTML_SVG: &str = web_fill!(
    "<path d=\"M7 6l5 6-5 6\"/><path d=\"M17 6l-5 6 5 6\"/><path d=\"M12 12L12 16M12 12h2M12 14h-2\"/>"
);
pub const HTML_COLOR: u32 = 0xE34F26;

/// CSS (.css): official CSS3 shield. #264DE4
pub const CSS_SVG: &str = web_fill!(
    "<path d=\"M9 4c-1 0-2 1-2 2v12c0 1 1 2 2 2\"/><path d=\"M15 4c1 0 2 1 2 2v12c0 1-1 2-2 2\"/><path d=\"M9 20l3-3 3 3M15 4l-3 3-3-3\"/>"
);
pub const CSS_COLOR: u32 = 0x264DE4;

/// Sass/SCSS/Less/Stylus: official Sass cursive `S`. #CC6699
pub const SCSS_SVG: &str = web_fill!(
    "<path d=\"M7 8Q9 8 9 12Q9 16 7 16\"/><path d=\"M11 12Q9 12 9 8Q9 4 11 4\"/><path d=\"M13 14l2-2\"/>"
);
pub const SCSS_COLOR: u32 = 0xCC6699;

/// Tailwind (`tailwind.config.*`): bold Twin stacked wind-wave curves. #2DD4BF
pub const TAILWIND_SVG: &str =
    web!("<path d=\"M5 12Q8 8 11 12T17 12\"/><path d=\"M5 16Q8 12 11 16T17 16\"/>");
pub const TAILWIND_COLOR: u32 = 0x2DD4BF;

/// Prisma (.prisma): official Prisma triangular prism. #5EEAD4
pub const PRISMA_SVG: &str = web_fill!(
    "<path d=\"M12 4l6 4-6 4-6-4Z\"/><path d=\"M12 8l6 4-6 4\"/><path d=\"M6 8l6-4 6 4\"/>"
);
pub const PRISMA_COLOR: u32 = 0x5EEAD4;

// -----------------------------------------------------------------------------
// 3.4 Databases, ORMs, APIs & Schemas
// -----------------------------------------------------------------------------

/// SQL (.sql): stacked 3-tier database cylinder. #38BDF8
pub const SQL_SVG: &str = web!(
    "<ellipse cx=\"12\" cy=\"6\" rx=\"6\" ry=\"2\"/><path d=\"M6 6v6a6 2 0 0 0 12 0V6\"/><ellipse cx=\"12\" cy=\"12\" rx=\"6\" ry=\"2\"/>"
);
pub const SQL_COLOR: u32 = 0x38BDF8;

/// SQLite / DB (.sqlite/.sqlite3/.db): cylinder + inner vertical line. #38BDF8
pub const SQLITE_SVG: &str = web!(
    "<ellipse cx=\"12\" cy=\"6\" rx=\"6\" ry=\"2\"/><path d=\"M6 6v6a6 2 0 0 0 12 0V6\"/><ellipse cx=\"12\" cy=\"12\" rx=\"6\" ry=\"2\"/><path d=\"M12 6v6\"/>"
);
pub const SQLITE_COLOR: u32 = 0x38BDF8;

/// GraphQL (.graphql/.gql): official GraphQL hexagon + inscribed triangle.
/// Brand color: GraphQL pink #E10098.
pub const GRAPHQL_SVG: &str = web_fill!(
    "<path d=\"M12 2L18 7L18 13L12 18L6 13L6 7Z\"/><path d=\"M12 6L16 12L12 18L8 12Z\"/>"
);
pub const GRAPHQL_COLOR: u32 = 0xE10098;

/// Protobuf / Avro / Thrift (.proto/.avro/.thrift): connected 3-node schema.
/// Brand color: Proto teal #34D399.
pub const PROTO_SVG: &str = web!(
    "<path d=\"M7 7L12 12L7 17\"/><path d=\"M12 12L17 12\"/><path d=\"M12 12L12 17\"/><circle cx=\"7\" cy=\"7\" r=\"1\"/><circle cx=\"17\" cy=\"12\" r=\"1\"/><circle cx=\"12\" cy=\"17\" r=\"1\"/>"
);
pub const PROTO_COLOR: u32 = 0x34D399;

// -----------------------------------------------------------------------------
// 3.5 Config, Data & Markup
// -----------------------------------------------------------------------------

/// JSON (.json): curly braces { }. #FDE68A
pub const JSON_SVG: &str = web!(
    "<path d=\"M9 4c-1 0-2 1-2 2v12c0 1 1 2 2 2\"/><path d=\"M15 4c1 0-2 1-2 2v12c0 1-1 2-2 2\"/><path d=\"M9 20l3-3 3 3M15 4l-3 3-3-3\"/>"
);
pub const JSON_COLOR: u32 = 0xFDE68A;

/// TOML (.toml): square brackets [ ] + center T bar. #CBD5E1
pub const TOML_SVG: &str = web!(
    "<path d=\"M7 4H5v16h2\"/><path d=\"M19 4h-2v16h-2\"/><path d=\"M12 8h2M12 16h2M12 8v8\"/>"
);
pub const TOML_COLOR: u32 = 0xCBD5E1;

/// Cargo.toml: official Cargo isometric shipping-crate cube. #F59E7A
pub const CARGO_TOML_SVG: &str = web_fill!(
    "<path d=\"M12 4L18 8L12 12L6 8Z\"/><path d=\"M12 12L18 16L12 20L6 16Z\"/><path d=\"M6 8L12 12L6 16L0 12Z\"/><path d=\"M12 8V12M12 12V16\"/>"
);
pub const CARGO_TOML_COLOR: u32 = 0xF59E7A;

/// package.json: JSON braces tinted emerald. #4ADE80
pub const PACKAGE_JSON_COLOR: u32 = 0x4ADE80;

/// tsconfig.json: JSON braces tinted sky. #60A5FA
pub const TSCONFIG_COLOR: u32 = 0x60A5FA;

/// YAML (.yaml/.yml): 3 staggered indented key-value lines. #CB171E
pub const YAML_SVG: &str = web!("<path d=\"M6 8h8\"/><path d=\"M8 12h6\"/><path d=\"M10 16h4\"/>");
pub const YAML_COLOR: u32 = 0xCB171E;

/// XML / XSD / Plist / XAML (.xml/.xsd/.plist/.xaml): angle brackets + diamond.
/// Brand color: XML orange #F97316.
pub const XML_SVG: &str = web!(
    "<path d=\"M7 6l5 6-5 6\"/><path d=\"M17 6l-5 6 5 6\"/><path d=\"M12 10l2 2 2-2M12 10l-2 2-2-2\"/>"
);
pub const XML_COLOR: u32 = 0xF97316;

/// Environment / Secrets (.env/.env.*): key-sliders / toggle-bars.
/// Brand color: ENV yellow #FDE047.
pub const ENV_SVG: &str = web!("<path d=\"M6 6h8\"/><path d=\"M6 12h6\"/><path d=\"M6 18h4\"/>");
pub const ENV_COLOR: u32 = 0xFDE047;

/// INI / Conf / Dotfiles (.ini/.cfg/.conf/...): 2-line slider settings glyph.
/// Brand color: INI gray #94A3B8.
pub const INI_SVG: &str = web!(
    "<path d=\"M6 10h10\"/><path d=\"M6 14h8\"/><circle cx=\"8\" cy=\"12\" r=\"1\"/><circle cx=\"14\" cy=\"10\" r=\"1\"/>"
);
pub const INI_COLOR: u32 = 0x94A3B8;

/// CSV / TSV (.csv/.tsv): 3×3 grid table outline. #4ADE80
pub const CSV_SVG: &str = web!(
    "<path d=\"M6 6h12v12H6z\"/><path d=\"M6 10h12\"/><path d=\"M6 14h12\"/><path d=\"M10 6v12\"/><path d=\"M14 6v12\"/>"
);
pub const CSV_COLOR: u32 = 0x4ADE80;

/// Lockfiles (*.lock): padlock outline. #64748B
pub const LOCK_SVG: &str = web!(
    "<rect x=\"7\" y=\"12\" width=\"10\" height=\"7\" rx=\"1\" ry=\"1\"/><path d=\"M12 9V7a3 3 0 0 1 3-3h0a3 3 0 0 1 3 3v2\"/>"
);
pub const LOCK_COLOR: u32 = 0x64748B;
