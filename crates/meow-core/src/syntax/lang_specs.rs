//! Language specifications for the data-driven generic tokenizer.
//! Aggregates specs from multiple spec modules.

pub(crate) use super::c_cpp_specs::C_CPP_SPECS;
pub(crate) use super::csharp_java_specs::CSHARP_JAVA_SPECS;
pub(crate) use super::dart_scala_specs::DART_SCALA_SPECS;
pub(crate) use super::elixir_haskell_r_julia_specs::ELIXIR_HASKELL_R_JULIA_SPECS;
pub(crate) use super::kotlin_swift_zig_specs::KOTLIN_SWIFT_ZIG_SPECS;
pub(crate) use super::ruby_php_lua_specs::RUBY_PHP_LUA_SPECS;
pub(crate) use super::shell_docker_makefile_nix_terraform_graphql_env_wasm_specs::SHELL_DOCKER_MAKEFILE_NIX_TERRAFORM_GRAPHQL_ENV_WASM_SPECS;
pub(crate) use super::sql_yaml_specs::SQL_YAML_SPECS;

use super::LangSpec;

/// Look up the `LangSpec` for a `Language`. Returns `None` for languages
/// handled by dedicated tokenizers (markup, styles_config).
pub(crate) fn lang_spec(lang: super::Language) -> Option<LangSpec> {
    C_CPP_SPECS
        .iter()
        .chain(CSHARP_JAVA_SPECS.iter())
        .chain(DART_SCALA_SPECS.iter())
        .chain(ELIXIR_HASKELL_R_JULIA_SPECS.iter())
        .chain(KOTLIN_SWIFT_ZIG_SPECS.iter())
        .chain(RUBY_PHP_LUA_SPECS.iter())
        .chain(SHELL_DOCKER_MAKEFILE_NIX_TERRAFORM_GRAPHQL_ENV_WASM_SPECS.iter())
        .chain(SQL_YAML_SPECS.iter())
        .find(|(l, _)| *l == lang)
        .map(|(_, s)| *s)
}
