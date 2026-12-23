//! Unit tests for `meow_core::symbols` — pure-Rust symbol extraction.

use meow_core::Language;
use meow_core::symbols::{extract_symbols, SymbolKind};

#[test]
fn rust_symbols() {
    let text = "fn foo() {}\nstruct Bar {\n}\nenum Baz { A }\ntrait Qux {}\nimpl Foo for Bar {}\nconst C: i32 = 1;\n";
    let syms = extract_symbols(text, Language::Rust);
    let kinds: Vec<(String, &'static str, usize)> = syms
        .iter()
        .map(|s| (s.name.clone(), s.kind.badge(), s.line))
        .collect();
    assert_eq!(
        kinds,
        vec![
            ("foo".into(), "fn", 0),
            ("Bar".into(), "st", 1),
            ("Baz".into(), "en", 3),
            ("Qux".into(), "tr", 4),
            ("Foo".into(), "im", 5),
            ("C".into(), "co", 6),
        ]
    );
}

#[test]
fn ts_js_symbols() {
    let text =
        "function f() {}\nclass A {}\ninterface B {}\ntype C = string;\nconst d = 1;\nlet e = 2;\n";
    let syms = extract_symbols(text, Language::TypeScript);
    let names: Vec<String> = syms.iter().map(|s| s.name.clone()).collect();
    assert_eq!(names, vec!["f", "A", "B", "C", "d", "e"]);
    let badges: Vec<&'static str> = syms.iter().map(|s| s.kind.badge()).collect();
    assert_eq!(badges, vec!["fn", "cl", "if", "if", "co", "co"]);
}

#[test]
fn python_symbols() {
    let text = "def f():\n    pass\nclass A:\n    pass\n";
    let syms = extract_symbols(text, Language::Python);
    let names: Vec<String> = syms.iter().map(|s| s.name.clone()).collect();
    assert_eq!(names, vec!["f", "A"]);
}

#[test]
fn go_symbols() {
    let text = "func (r Receiver) Method() {}\ntype MyStruct struct{}\n";
    let syms = extract_symbols(text, Language::Go);
    let names: Vec<String> = syms.iter().map(|s| s.name.clone()).collect();
    assert_eq!(names, vec!["Method", "MyStruct"]);
}

#[test]
fn c_cpp_symbols() {
    let text = "struct Point { int x; };\nclass Shape { };\nenum Color { RED };\n";
    let syms = extract_symbols(text, Language::Cpp);
    let names: Vec<String> = syms.iter().map(|s| s.name.clone()).collect();
    assert_eq!(names, vec!["Point", "Shape", "Color"]);
}

#[test]
fn markdown_headings() {
    let text = "# Top\n## Sub\n### Deep\nnot a heading\n";
    let syms = extract_symbols(text, Language::Markdown);
    let names: Vec<String> = syms.iter().map(|s| s.name.clone()).collect();
    assert_eq!(names, vec!["Top", "Sub", "Deep"]);
    assert_eq!(
        syms.iter().map(|s| s.line).collect::<Vec<_>>(),
        vec![0, 1, 2]
    );
}

#[test]
fn badges() {
    assert_eq!(SymbolKind::Function.badge(), "fn");
    assert_eq!(SymbolKind::Struct.badge(), "st");
    assert_eq!(SymbolKind::Enum.badge(), "en");
    assert_eq!(SymbolKind::Trait.badge(), "tr");
    assert_eq!(SymbolKind::Impl.badge(), "im");
    assert_eq!(SymbolKind::Class.badge(), "cl");
    assert_eq!(SymbolKind::Interface.badge(), "if");
    assert_eq!(SymbolKind::Const.badge(), "co");
    assert_eq!(SymbolKind::Heading.badge(), "h#");
}

#[test]
fn comments_and_attributes_skipped() {
    let text = "// fn not_a_symbol()\n#![attribute]\nfn real() {}\n";
    let syms = extract_symbols(text, Language::Rust);
    assert_eq!(syms.len(), 1);
    assert_eq!(syms[0].name, "real");
}
