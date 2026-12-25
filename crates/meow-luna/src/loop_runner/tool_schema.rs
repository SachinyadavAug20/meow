//! Deterministic JSON tool definitions for `read_file`, `list_dir`,
//! `search_workspace`, `propose_file_edit`, and `run_verification`.
//!
//! Produced as plain `serde_json::Value` so they can be embedded in
//! OpenAI-compatible, Anthropic, and Gemini function-calling payloads without
//! pulling in any provider-specific types.

use serde_json::json;

/// Which provider flavor the schema is being formatted for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ToolSchemaFormat {
    /// OpenAI-compatible `"type": "function"` entries.
    OpenAI,
    /// Anthropic `input_schema` entries.
    Anthropic,
    /// Gemini `functionDeclarations` entries.
    Gemini,
}

/// A single tool's JSON schema, keyed by tool name.
#[derive(Debug, Clone)]
pub struct ToolSchema {
    pub name: &'static str,
    pub description: &'static str,
    pub parameters: serde_json::Value,
}

/// All five tool schemas, formatted for the given provider flavor.
pub fn tool_schemas(fmt: ToolSchemaFormat) -> Vec<serde_json::Value> {
    let schemas = [
        ToolSchema {
            name: "read_file",
            description: concat!(
                "Read the contents of a file within the workspace. ",
                "Returns up to 64 KB, optionally bounded by 1-based line numbers."
            ),
            parameters: json!({
                "type": "object",
                "properties": {
                    "path": { "type": "string", "description": "Workspace-relative path of the file to read." },
                    "start_line": { "type": "integer", "description": "1-based inclusive start line (optional)." },
                    "end_line": { "type": "integer", "description": "1-based inclusive end line (optional)." }
                },
                "required": ["path"]
            }),
        },
        ToolSchema {
            name: "list_dir",
            description: concat!(
                "List the entries of a directory within the workspace. ",
                "Returns sorted `[d]`/`[f]` markers, capped at 500 entries, respecting .gitignore."
            ),
            parameters: json!({
                "type": "object",
                "properties": {
                    "path": { "type": "string", "description": "Workspace-relative path of the directory to list." }
                },
                "required": ["path"]
            }),
        },
        ToolSchema {
            name: "search_workspace",
            description: concat!(
                "Search the workspace for a literal substring query. ",
                "Returns up to 100 matches as `path:line:content`, respecting .gitignore."
            ),
            parameters: json!({
                "type": "object",
                "properties": {
                    "query": { "type": "string", "description": "Literal substring to search for." }
                },
                "required": ["query"]
            }),
        },
        ToolSchema {
            name: "propose_file_edit",
            description: concat!(
                "Propose a file edit. Either replace the whole file with ",
                "new_content, or do a targeted search-and-replace with ",
                "old_str/new_str (exactly one match required). Produces a ",
                "unified diff for user approval; the file is NOT written until ",
                "the user accepts."
            ),
            parameters: json!({
                "type": "object",
                "properties": {
                    "path": { "type": "string", "description": "Workspace-relative path of the file to edit." },
                    "new_content": { "type": "string", "description": "Complete new file content (full replacement; used for new files)." },
                    "old_str": { "type": "string", "description": "Exact single substring to replace (search-and-replace mode)." },
                    "new_str": { "type": "string", "description": "Replacement text for old_str." }
                },
                "required": ["path"]
            }),
        },
        ToolSchema {
            name: "run_verification",
            description: concat!(
                "Run a shell verification command (e.g. a test suite, ",
                "linter, or build) with a configurable timeout. Returns exit ",
                "code, stdout, stderr, and whether it passed."
            ),
            parameters: json!({
                "type": "object",
                "properties": {
                    "cmd": { "type": "string", "description": "Shell command to execute." },
                    "timeout_secs": { "type": "integer", "description": "Timeout in seconds (optional, default 120)." }
                },
                "required": ["cmd"]
            }),
        },
    ];

    schemas
        .into_iter()
        .map(|s| match fmt {
            ToolSchemaFormat::OpenAI => json!({
                "type": "function",
                "function": {
                    "name": s.name,
                    "description": s.description,
                    "parameters": s.parameters,
                },
            }),
            ToolSchemaFormat::Anthropic => json!({
                "name": s.name,
                "description": s.description,
                "input_schema": s.parameters,
            }),
            ToolSchemaFormat::Gemini => json!({
                "name": s.name,
                "description": s.description,
                "parameters": s.parameters,
            }),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn openai_schemas_have_function_wrapper() {
        let schemas = tool_schemas(ToolSchemaFormat::OpenAI);
        assert_eq!(schemas.len(), 5);
        for s in &schemas {
            assert_eq!(s.get("type").and_then(|v| v.as_str()), Some("function"));
            assert!(s.get("function").is_some());
        }
    }

    #[test]
    fn anthropic_schemas_have_input_schema() {
        let schemas = tool_schemas(ToolSchemaFormat::Anthropic);
        assert_eq!(schemas.len(), 5);
        for s in &schemas {
            assert!(s.get("name").is_some());
            assert!(s.get("input_schema").is_some());
            assert!(s.get("type").is_none());
        }
    }

    #[test]
    fn gemini_schemas_have_parameters() {
        let schemas = tool_schemas(ToolSchemaFormat::Gemini);
        assert_eq!(schemas.len(), 5);
        for s in &schemas {
            assert!(s.get("name").is_some());
            assert!(s.get("parameters").is_some());
        }
    }

    #[test]
    fn all_required_tools_present() {
        let schemas = tool_schemas(ToolSchemaFormat::OpenAI);
        let names: Vec<&str> = schemas
            .iter()
            .filter_map(|s| {
                s.get("function")
                    .and_then(|f| f.get("name").and_then(|n| n.as_str()))
            })
            .collect();
        assert!(names.contains(&"read_file"));
        assert!(names.contains(&"list_dir"));
        assert!(names.contains(&"search_workspace"));
        assert!(names.contains(&"propose_file_edit"));
        assert!(names.contains(&"run_verification"));
    }
}
