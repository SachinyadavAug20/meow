//! Glyph data for the 3.1 & 3.2 language categories: all `*_SVG` and `*_COLOR`
//! constants. Kept in a dedicated file so `svg_code.rs` stays under the 300 LOC
//! cap.

macro_rules! code {
    ($svg:expr) => {{
        concat!(
            "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"24\" height=\"24\" viewBox=\"0 0 24 24\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"1.75\" stroke-linecap=\"round\" stroke-linejoin=\"round\">",
            $svg,
            "</svg>"
        )
    }};
}

// -----------------------------------------------------------------------------
// 3.1 Systems, Compiled & Low-Level Languages
// -----------------------------------------------------------------------------

/// Rust (.rs): 6-tooth gear ring + inner circle. #F59E7A
pub const RUST_SVG: &str = code!(
    "<circle cx=\"12\" cy=\"12\" r=\"3\"/><line x1=\"17.5\" y1=\"12\" x2=\"20.5\" y2=\"12\"/><line x1=\"14.75\" y1=\"16.77\" x2=\"16.25\" y2=\"19.36\"/><line x1=\"9.25\" y1=\"16.77\" x2=\"7.75\" y2=\"19.36\"/><line x1=\"7.75\" y1=\"7.23\" x2=\"6.25\" y2=\"4.64\"/><line x1=\"16.25\" y1=\"4.64\" x2=\"17.75\" y2=\"7.23\"/><line x1=\"12\" y1=\"4.5\" x2=\"12\" y2=\"2.5\"/><line x1=\"12\" y1=\"19.5\" x2=\"12\" y2=\"21.5\"/>"
);
pub const RUST_COLOR: u32 = 0xF59E7A;

/// C (.c/.h): open circular C arc (+ tiny top-right dot for .h). #7DD3FC
pub const C_SVG: &str = code!("<path d=\"M12 2.5a9.5 9.5 0 0 0 0 19\"/>");
pub const C_COLOR: u32 = 0x7DD3FC;
/// C (.h): tiny top-right dot for header files. #7DD3FC
pub const C_H_DOT_SVG: &str =
    code!("<path d=\"M12 2.5a9.5 9.5 0 0 0 0 19\"/><circle cx=\"19.5\" cy=\"4.5\" r=\"1\"/>");
pub const C_H_COLOR: u32 = 0x7DD3FC;

/// C++ (.cpp/.hpp/...): open C arc + two compact ++ crosses. #60A5FA
pub const CPP_SVG: &str = code!(
    "<path d=\"M12 2.5a9.5 9.5 0 0 0 0 19\"/><path d=\"M17.5 6.5h-3v3M16 5v3h3M20.5 6.5h-3v3M19 5v3h3\"/>"
);
pub const CPP_COLOR: u32 = 0x60A5FA;

/// Go (.go): horizontal motion lines + minimal oval mark. #67E8F9
pub const GO_SVG: &str =
    code!("<path d=\"M5 12h8M5 15h5M14 9h5\"/><ellipse cx=\"12\" cy=\"12\" rx=\"4\" ry=\"2\"/>");
pub const GO_COLOR: u32 = 0x67E8F9;

/// Zig (.zig): sharp geometric lightning Z stroke. #FBBF24
pub const ZIG_SVG: &str = code!("<path d=\"M4.5 4.5h7l-5 8h7\"/>");
pub const ZIG_COLOR: u32 = 0xFBBF24;

/// Swift (.swift): twin swooping bird-wing arcs. #FB923C
pub const SWIFT_SVG: &str = code!("<path d=\"M5 12Q12 4 19 12M5 12Q12 20 19 12\"/>");
pub const SWIFT_COLOR: u32 = 0xFB923C;

/// C# (.cs): slanted # hash mark. #A78BFA
pub const CS_SVG: &str = code!("<path d=\"M7 7l5 5M7 12l5-5M9.5 4.5v15M14.5 4.5v15\"/>");
pub const CS_COLOR: u32 = 0xA78BFA;

/// F# (.fs/.fsx/.fsi): opposing split chevrons < >. #38BDF8
pub const FS_SVG: &str = code!("<path d=\"M7 6l5 6-5 6M17 6l-5 6 5 6\"/>");
pub const FS_COLOR: u32 = 0x38BDF8;

/// Java (.java/.jar/.class): cup silhouette + 2 rising steam waves. #F87171
pub const JAVA_SVG: &str = code!(
    "<path d=\"M7 18h10a4 4 0 0 0 4-4v-6H3v6a4 4 0 0 0 4 4Z\"/><path d=\"M9 12Q10 8 11 12M13 12Q14 8 15 12\"/>"
);
pub const JAVA_COLOR: u32 = 0xF87171;

/// Kotlin (.kt/.kts): folded K-ribbon polygon. #C084FC
pub const KOTLIN_SVG: &str = code!("<path d=\"M7 6l5 6 5-6M7 18l5-6 5 6M7 12h10\"/>");
pub const KOTLIN_COLOR: u32 = 0xC084FC;

/// Scala (.scala/.sc): 3 stacked slanted ribbon bars. #FB7185
pub const SCALA_SVG: &str = code!("<path d=\"M5 7l4 4M5 12l4 4M5 17l4 4\"/>");
pub const SCALA_COLOR: u32 = 0xFB7185;

/// Dart (.dart): minimalist geometric dart / origami chevron. #38BDF8
pub const DART_SVG: &str = code!("<path d=\"M5 12l7-5 7 5M7 9l5 3-5 3M7 15l5-3-5-3\"/>");
pub const DART_COLOR: u32 = 0x38BDF8;

/// WebAssembly (.wasm/.wat): microchip square with notch + 4 pin stubs. #A78BFA
pub const WASM_SVG: &str = code!(
    "<rect x=\"5\" y=\"5\" width=\"14\" height=\"14\" rx=\"1\" ry=\"1\"/><path d=\"M5 12V5M19 12V5M12 19V5\"/><path d=\"M12 19V12M12 5V12\"/>"
);
pub const WASM_COLOR: u32 = 0xA78BFA;

/// Assembly (.asm/.s/.S/.nasm): CPU die square + 8 perimeter pin lines. #94A3B8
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

/// Obj-C (.m/.mm): twin rings (distinct hue from Odin per spec grouping). #38BDF8
pub const OBJC_SVG: &str = code!(
    "<circle cx=\"10\" cy=\"12\" r=\"3\"/><circle cx=\"14\" cy=\"12\" r=\"3\"/><path d=\"M10 15h4\"/>"
);
pub const OBJC_COLOR: u32 = 0x38BDF8;

// -----------------------------------------------------------------------------
// 3.2 Scripting, Dynamic, Functional & Scientific Languages
// -----------------------------------------------------------------------------

/// Python (.py/.pyi/.pyw): official twin-interlocking-snakes silhouette. #FACC15
pub const PYTHON_SVG: &str = code!(
    "<path d=\"M4 8c0-2.2 1.8-4 4-4s4 1.8 4 4c0 1.1-1.8 2-4 2s-4-0.9-4-2ZM20 16c0-2.2-1.8-4-4-4s-4 1.8-4 4c0 1.1 1.8 2 4 2s4-0.9 4-2Z\"/>"
);
pub const PYTHON_COLOR: u32 = 0xFACC15;
/// Python notebook (.ipynb): same loops + badge dot. #FACC15
pub const IPYNB_SVG: &str = code!(
    "<path d=\"M4 8c0-2.2 1.8-4 4-4s4 1.8 4 4c0 1.1-1.8 2-4 2s-4-0.9-4-2ZM20 16c0-2.2-1.8-4-4-4s-4 1.8-4 4c0 1.1 1.8 2 4 2s4-0.9 4-2Z\"/><circle cx=\"20\" cy=\"4\" r=\"1.5\"/>"
);
pub const IPYNB_COLOR: u32 = 0xFACC15;

/// Ruby (.rb/.erb/.gemspec): faceted gem/diamond outline. #FB7185
pub const RUBY_SVG: &str = code!(
    "<path d=\"M12 4l6 6-6 6-6-6Z\"/><path d=\"M12 4l-2 4 2 4\"/><path d=\"M12 10l2 4-2 4\"/>"
);
pub const RUBY_COLOR: u32 = 0xFB7185;

/// PHP (.php/.blade.php): horizontal oval with inner <> strokes. #818CF8
pub const PHP_SVG: &str = code!(
    "<ellipse cx=\"12\" cy=\"12\" rx=\"8\" ry=\"4\"/><path d=\"M10 9l2 2-2 2M14 9l-2 2 2 2\"/>"
);
pub const PHP_COLOR: u32 = 0x818CF8;

/// Lua (.lua): planet circle + small orbiting moon circle. #60A5FA
pub const LUA_SVG: &str =
    code!("<circle cx=\"12\" cy=\"12\" r=\"5\"/><circle cx=\"16\" cy=\"9\" r=\"2\"/>");
pub const LUA_COLOR: u32 = 0x60A5FA;

/// Elixir (.ex/.exs/.eex/.heex): teardrop / droplet. #C084FC
pub const ELIXIR_SVG: &str =
    code!("<path d=\"M12 7a5 5 0 0 0-5 5v3a5 5 0 0 0 10 0v-3a5 5 0 0 0-5-5Z\"/>");
pub const ELIXIR_COLOR: u32 = 0xC084FC;
/// Erlang (.erl/.hrl): same droplet family. #C084FC
pub const ERLANG_SVG: &str = ELIXIR_SVG;
pub const ERLANG_COLOR: u32 = 0xC084FC;

/// Haskell (.hs/.lhs): crisp geometric lambda λ. #A78BFA
pub const HS_SVG: &str = code!("<path d=\"M7 7h2v10h-2M11 7l-2 10\"/><path d=\"M9 12h4\"/>");
pub const HS_COLOR: u32 = 0xA78BFA;
/// OCaml (.ml/.mli): lambda. #FB923C
pub const ML_SVG: &str = HS_SVG;
pub const ML_COLOR: u32 = 0xFB923C;
/// Elm (.elm): lambda. #38BDF8
pub const ELM_SVG: &str = HS_SVG;
pub const ELM_COLOR: u32 = 0x38BDF8;

/// Julia (.jl): 3-circle equilateral triad. #A78BFA
pub const JL_SVG: &str = code!(
    "<circle cx=\"12\" cy=\"6\" r=\"2\"/><circle cx=\"7\" cy=\"15\" r=\"2\"/><circle cx=\"17\" cy=\"15\" r=\"2\"/><path d=\"M12 8L7 13L17 13Z\"/>"
);
pub const JL_COLOR: u32 = 0xA78BFA;

/// R (.r/.R/.rmd): trend-line curve inside L-axes. #60A5FA
pub const R_SVG: &str = code!("<path d=\"M4 18V4H18M4 18Q9 8 14 18\"/>");
pub const R_COLOR: u32 = 0x60A5FA;
/// MATLAB (.mat): same L-axes trend. #60A5FA
pub const MATLAB_SVG: &str = R_SVG;
pub const MATLAB_COLOR: u32 = 0x60A5FA;

/// Solidity (.sol): stacked geometric octahedron diamond. #94A3B8
pub const SOLIDITY_SVG: &str = code!(
    "<path d=\"M12 4l5 6-5 6-5-6Z\"/><path d=\"M12 10l5 4-5 4\"/><path d=\"M7 10l5 4-5 4\"/>"
);
pub const SOLIDITY_COLOR: u32 = 0x94A3B8;

/// Perl (.pl/.pm): stylized wave/tilde curve. #67E8F9
pub const PERL_SVG: &str = code!("<path d=\"M5 12Q8 8 11 12T17 12\"/>");
pub const PERL_COLOR: u32 = 0x67E8F9;
