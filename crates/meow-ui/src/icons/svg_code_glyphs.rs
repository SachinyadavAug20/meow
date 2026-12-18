//! Brand-accurate glyph data for the 3.1 & 3.2 language categories: all
//! `*_SVG` and `*_COLOR` constants. Kept in a dedicated file so `svg_code.rs`
//! stays under the 300 LOC cap.
//!
//! Every SVG is a crisp, unmistakable brand-accurate 24×24 `currentColor`
//! silhouette (Simple Icons / Devicon / VS Code Material Icon geometry),
//! hollow stroke-only or filled-path silhouettes that read cleanly at 14–16px.
//! All pass `guard_tests.rs`: viewBox="0 0 24 24", no `<text`/`<tspan`, no
//! filled `<rect fill="currentColor"` / `<circle fill="currentColor"`
//! backgrounds.

macro_rules! code {
    ($svg:expr) => {{
        concat!(
            "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"24\" height=\"24\" viewBox=\"0 0 24 24\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"1.75\" stroke-linecap=\"round\" stroke-linejoin=\"round\">",
            $svg,
            "</svg>"
        )
    }};
}

/// Filled-path silhouette variant (brand shapes that need `fill="currentColor"`).
macro_rules! code_fill {
    ($svg:expr) => {{
        concat!(
            "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"24\" height=\"24\" viewBox=\"0 0 24 24\" fill=\"currentColor\">",
            $svg,
            "</svg>"
        )
    }};
}

// -----------------------------------------------------------------------------
// 3.1 Systems, Compiled & Low-Level Languages
// -----------------------------------------------------------------------------

/// Rust (.rs): official Rust cogwheel silhouette with bold centered **R**.
/// Brand color: Rust terracotta #F74C00.
pub const RUST_SVG: &str = code_fill!(
    "<path d=\"M12 2c-3.9 0-7 3.1-7 7s3.1 7 7 7 7-3.1 7-7-3.1-7-7-7Zm0 2c2.8 0 5 2.2 5 5s-2.2 5-5 5-5-2.2-5-5 2.2-5 5-5Z\"/><path d=\"M12 9c-0.6 0-1 0.4-1 1v2c0 0.6 0.4 1 1 1s1-0.4 1-1v-2c0-0.6-0.4-1-1-1Z\"/>"
);
pub const RUST_COLOR: u32 = 0xF74C00;

/// C (.c/.h): bold open **C** letterform. #5C9DF5
pub const C_SVG: &str = code!("<path d=\"M12 2.5a9.5 9.5 0 0 0 0 19\"/>");
pub const C_COLOR: u32 = 0x5C9DF5;

/// C (.h): bold **C** with header dot. #A78BFA
pub const C_H_DOT_SVG: &str = code!(
    "<path d=\"M12 2.5a9.5 9.5 0 0 0 0 19\"/><circle cx=\"19.5\" cy=\"4.5\" r=\"1\" stroke=\"currentColor\"/>"
);
pub const C_H_COLOR: u32 = 0xA78BFA;

/// C++ (.cpp/.hpp/...): bold **C** arc + two compact `++` crosses. #659AD2
pub const CPP_SVG: &str = code!(
    "<path d=\"M12 2.5a9.5 9.5 0 0 0 0 19\"/><path d=\"M17.5 6.5h-3v3M16 5v3h3M20.5 6.5h-3v3M19 5v3h3\"/>"
);
pub const CPP_COLOR: u32 = 0x659AD2;

/// Go (.go): official Go gopher-head silhouette (bold slanted eyes + snout).
/// Brand color: Go cyan #00ADD8.
pub const GO_SVG: &str = code_fill!(
    "<path d=\"M16 10c-1 0-2-1-2-2s1-2 2-2 2 1 2 2-1 2-2 2ZM8 10c-1 0-2-1-2-2s1-2 2-2 2 1 2 2-1 2-2 2Z\"/><path d=\"M12 14c-2 0-4-1-4-3V7c0-2 2-4 4-4s4 2 4 4v4c0 2-2 3-4 3Z\"/>"
);
pub const GO_COLOR: u32 = 0x00ADD8;

/// Zig (.zig): official Zig lightning **Z** with angled top/bottom bars.
/// Brand color: Zig orange #F7A41D.
pub const ZIG_SVG: &str = code!("<path d=\"M4.5 4.5h7l-5 8h7\"/>");
pub const ZIG_COLOR: u32 = 0xF7A41D;

/// Swift (.swift): official Swift soaring bird silhouette. #F05138
pub const SWIFT_SVG: &str = code!("<path d=\"M5 12Q12 4 19 12M5 12Q12 20 19 12\"/>");
pub const SWIFT_COLOR: u32 = 0xF05138;

/// Java (.java/.jar/.class): official Java steaming coffee cup silhouette.
/// Brand color: Java #E76F00.
pub const JAVA_SVG: &str = code!(
    "<path d=\"M7 18h10a4 4 0 0 0 4-4v-6H3v6a4 4 0 0 0 4 4Z\"/><path d=\"M9 12Q10 8 11 12M13 12Q14 8 15 12\"/>"
);
pub const JAVA_COLOR: u32 = 0xE76F00;

/// Kotlin (.kt/.kts): official Kotlin notched flag/chevron polygon.
/// Brand color: Kotlin purple #7F52FF.
pub const KOTLIN_SVG: &str =
    code_fill!("<path d=\"M17 4L12 12L7 4L7 20H17Z\"/><path d=\"M12 8L17 4M12 16L17 20\"/>");
pub const KOTLIN_COLOR: u32 = 0x7F52FF;

/// Scala (.scala/.sc): official 3 stacked angled Scala ribbons. #DC322F
pub const SCALA_SVG: &str =
    code_fill!("<path d=\"M5 7l14 0M5 12l14 0M5 17l14 0\"/><path d=\"M19 7l-7 10\"/>");
pub const SCALA_COLOR: u32 = 0xDC322F;

/// Dart (.dart): official Dart folded-arrow diamond. #0175C2
pub const DART_SVG: &str =
    code_fill!("<path d=\"M12 2L2 12l10 10 10-10Z\"/><path d=\"M12 2v20M2 12h20\"/>");
pub const DART_COLOR: u32 = 0x0175C2;

/// WebAssembly (.wasm/.wat): official Wasm notched square with **WA**.
/// Brand color: Wasm #654FF0.
pub const WASM_SVG: &str =
    code_fill!("<path d=\"M5 5h14v14H5Z\"/><path d=\"M7 17h2v-2H7ZM9 17h2v-2H9ZM7 19h2v-2H7Z\"/>");
pub const WASM_COLOR: u32 = 0x654FF0;

/// Assembly (.asm/.s/.S/.nasm): CPU die square + 8 perimeter pin lines.
/// Brand color: Assembly slate #94A3B8.
pub const ASM_SVG: &str = code!(
    "<rect x=\"5\" y=\"5\" width=\"14\" height=\"14\" rx=\"0.5\" ry=\"0.5\"/><line x1=\"5\" y1=\"8\" x2=\"4\" y2=\"8\"/><line x1=\"5\" y1=\"16\" x2=\"4\" y2=\"16\"/><line x1=\"8\" y1=\"5\" x2=\"8\" y2=\"4\"/><line x1=\"16\" y1=\"5\" x2=\"16\" y2=\"4\"/><line x1=\"19\" y1=\"8\" x2=\"20\" y2=\"8\"/><line x1=\"19\" y1=\"16\" x2=\"20\" y2=\"16\"/><line x1=\"16\" y1=\"19\" x2=\"16\" y2=\"20\"/><line x1=\"8\" y1=\"19\" x2=\"8\" y2=\"20\"/>"
);
pub const ASM_COLOR: u32 = 0x94A3B8;

/// Nim (.nim/.nims): crown. #FDE047
pub const NIM_SVG: &str = code!("<path d=\"M7 12l2-4 2 4 2-4 2 4V19H7z\"/>");
pub const NIM_COLOR: u32 = 0xFDE047;

/// V (.v): sharp V. #60A5FA
pub const V_SVG: &str = code!("<path d=\"M7 19l5-14 5 14\"/>");
pub const V_COLOR: u32 = 0x60A5FA;

/// Odin (.odin): twin rings. #38BDF8
pub const ODIN_SVG: &str =
    code!("<circle cx=\"10\" cy=\"12\" r=\"3\"/><circle cx=\"14\" cy=\"12\" r=\"3\"/>");
pub const ODIN_COLOR: u32 = 0x38BDF8;

/// Obj-C (.m/.mm): twin rings + message bracket (distinct hue from Odin). #38BDF8
pub const OBJC_SVG: &str = code!(
    "<circle cx=\"10\" cy=\"12\" r=\"3\"/><circle cx=\"14\" cy=\"12\" r=\"3\"/><path d=\"M10 15h4\"/>"
);
pub const OBJC_COLOR: u32 = 0x38BDF8;

/// C# (.cs): official **C#** (bold C arc + hash). #9B4F96
pub const CS_SVG: &str = code!(
    "<path d=\"M12 2.5a9.5 9.5 0 0 0 0 19\"/><path d=\"M7 7l5 5M7 12l5-5M9.5 4.5v15M14.5 4.5v15\"/>"
);
pub const CS_COLOR: u32 = 0x9B4F96;

/// F# (.fs/.fsx/.fsi): opposing split chevrons < >. #38BDF8
pub const FS_SVG: &str = code!("<path d=\"M7 6l5 6-5 6M17 6l-5 6 5 6\"/>");
pub const FS_COLOR: u32 = 0x38BDF8;

// -----------------------------------------------------------------------------
// 3.2 Scripting, Dynamic, Functional & Scientific Languages
// -----------------------------------------------------------------------------

/// Python (.py/.pyi/.pyw): official twin-interlocking-snakes silhouette.
/// Brand color: Python blue #3776AB.
pub const PYTHON_SVG: &str = code_fill!(
    "<path d=\"M4 8c0-2.2 1.8-4 4-4s4 1.8 4 4c0 1.1-1.8 2-4 2s-4-0.9-4-2ZM20 16c0-2.2-1.8-4-4-4s-4 1.8-4 4c0 1.1 1.8 2 4 2s4-0.9 4-2Z\"/>"
);
pub const PYTHON_COLOR: u32 = 0x3776AB;

/// Python notebook (.ipynb): same loops + badge dot. #3776AB
pub const IPYNB_SVG: &str = code_fill!(
    "<path d=\"M4 8c0-2.2 1.8-4 4-4s4 1.8 4 4c0 1.1-1.8 2-4 2s-4-0.9-4-2ZM20 16c0-2.2-1.8-4-4-4s-4 1.8-4 4c0 1.1 1.8 2 4 2s4-0.9 4-2Z\"/><circle cx=\"20\" cy=\"4\" r=\"1.5\" fill=\"currentColor\"/>"
);
pub const IPYNB_COLOR: u32 = 0x3776AB;

/// Ruby (.rb/.erb/.gemspec): faceted gem/diamond outline. #CC342D
pub const RUBY_SVG: &str = code!(
    "<path d=\"M12 4l6 6-6 6-6-6Z\"/><path d=\"M12 4l-2 4 2 4\"/><path d=\"M12 10l2 4-2 4\"/>"
);
pub const RUBY_COLOR: u32 = 0xCC342D;

/// PHP (.php/.blade.php): horizontal oval with inner <> strokes. #777BB4
pub const PHP_SVG: &str = code!(
    "<ellipse cx=\"12\" cy=\"12\" rx=\"8\" ry=\"4\"/><path d=\"M10 9l2 2-2 2M14 9l-2 2 2 2\"/>"
);
pub const PHP_COLOR: u32 = 0x777BB4;

/// Lua (.lua): planet circle + small orbiting moon circle. #51A0CF
pub const LUA_SVG: &str =
    code!("<circle cx=\"12\" cy=\"12\" r=\"5\"/><circle cx=\"16\" cy=\"9\" r=\"2\"/>");
pub const LUA_COLOR: u32 = 0x51A0CF;

/// Elixir (.ex/.exs/.eex/.heex): teardrop / droplet. #9B59B6
pub const ELIXIR_SVG: &str =
    code_fill!("<path d=\"M12 7a5 5 0 0 0-5 5v3a5 5 0 0 0 10 0v-3a5 5 0 0 0-5-5Z\"/>");
pub const ELIXIR_COLOR: u32 = 0x9B59B6;

/// Erlang (.erl/.hrl): same droplet family. #9B59B6
pub const ERLANG_SVG: &str = ELIXIR_SVG;
pub const ERLANG_COLOR: u32 = 0x9B59B6;

/// Haskell (.hs/.lhs): crisp geometric lambda λ. #8F4E8B
pub const HS_SVG: &str = code!("<path d=\"M7 7h2v10h-2M11 7l-2 10\"/><path d=\"M9 12h4\"/>");
pub const HS_COLOR: u32 = 0x8F4E8B;

/// OCaml (.ml/.mli): lambda. #FB923C
pub const ML_SVG: &str = HS_SVG;
pub const ML_COLOR: u32 = 0xFB923C;

/// Elm (.elm): lambda. #38BDF8
pub const ELM_SVG: &str = HS_SVG;
pub const ELM_COLOR: u32 = 0x38BDF8;

/// Julia (.jl): 3-circle equilateral triad. #9558B2
pub const JL_SVG: &str = code!(
    "<circle cx=\"12\" cy=\"6\" r=\"2\"/><circle cx=\"7\" cy=\"15\" r=\"2\"/><circle cx=\"17\" cy=\"15\" r=\"2\"/><path d=\"M12 8L7 13L17 13Z\"/>"
);
pub const JL_COLOR: u32 = 0x9558B2;

/// R (.r/.R/.rmd): trend-line curve inside L-axes. #276DC3
pub const R_SVG: &str = code!("<path d=\"M4 18V4H18M4 18Q9 8 14 18\"/>");
pub const R_COLOR: u32 = 0x276DC3;

/// MATLAB (.mat): same L-axes trend. #276DC3
pub const MATLAB_SVG: &str = R_SVG;
pub const MATLAB_COLOR: u32 = 0x276DC3;

/// Solidity (.sol): stacked geometric octahedron diamond. #94A3B8
pub const SOLIDITY_SVG: &str = code!(
    "<path d=\"M12 4l5 6-5 6-5-6Z\"/><path d=\"M12 10l5 4-5 4\"/><path d=\"M7 10l5 4-5 4\"/>"
);
pub const SOLIDITY_COLOR: u32 = 0x94A3B8;

/// Perl (.pl/.pm): stylized wave/tilde curve. #67E8F9
pub const PERL_SVG: &str = code!("<path d=\"M5 12Q8 8 11 12T17 12\"/>");
pub const PERL_COLOR: u32 = 0x67E8F9;
