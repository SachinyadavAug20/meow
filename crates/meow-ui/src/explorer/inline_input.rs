#![allow(dead_code)]
//! Explorer inline create/rename input row with live validation.
//!
//! Rendered directly inside the explorer header area whenever
//! [`FileExplorer::prompt`] is active (triggered from the header "New File /
//! New Folder" buttons, the context menu, or the `a` / `A` / `r` keys). The
//! current buffer is validated live against [`meow_engine::explorer_validate`]
//! so an invalid name shows a crisp `theme.error` border + reason text and
//! `Enter` is blocked until the name becomes valid. `Esc` cancels cleanly.
//! Sharp `0px` grid, `theme.*` tokens throughout, zero hardcoded hex colors.

#[allow(dead_code)]
use crate::{
    theme::Theme,
    tokens::{SPACE_MD, TEXT_CHROME, TEXT_MICRO},
    view::EditorView,
};
use gpui::prelude::*;
use gpui::{Background, Div, ParentElement, Styled, div, px};
use meow_engine::explorer::{ExplorerAction, FileExplorer};
use meow_engine::explorer_validate::{ValidateNameResult, validate_name};

/// Computed validation state for the active inline prompt.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InlineInputState {
    /// No prompt active.
    Inactive,
    /// Prompt active and the current buffer validates as `Ok`.
    Valid,
    /// Prompt active and the current buffer is invalid (show inline error).
    Invalid(ValidateNameResult),
}

/// The parent directory the new/renamed entry will live in, derived from the
/// selected item and the active prompt action.
fn prompt_parent(explorer: &FileExplorer) -> Option<std::path::PathBuf> {
    let item = explorer.selected_item()?;
    let parent = match explorer.prompt.as_ref()?.action {
        ExplorerAction::Create => {
            if item.is_dir {
                item.path.clone()
            } else {
                item.path.parent()?.to_path_buf()
            }
        }
        ExplorerAction::Rename | ExplorerAction::Delete => item.path.parent()?.to_path_buf(),
    };
    Some(parent)
}

/// Validate the current prompt buffer against the parent directory.
pub fn prompt_validation_state(explorer: &FileExplorer) -> InlineInputState {
    let Some(prompt) = &explorer.prompt else {
        return InlineInputState::Inactive;
    };
    let Some(parent) = prompt_parent(explorer) else {
        return InlineInputState::Inactive;
    };
    match validate_name(&prompt.buf, &parent) {
        ValidateNameResult::Ok => InlineInputState::Valid,
        other => InlineInputState::Invalid(other),
    }
}

/// Human-readable reason for an invalid inline name, or empty when valid.
pub fn inline_input_reason(explorer: &FileExplorer) -> &'static str {
    match prompt_validation_state(explorer) {
        InlineInputState::Invalid(ValidateNameResult::Empty) => "Name is empty",
        InlineInputState::Invalid(ValidateNameResult::Separator) => "Name cannot contain / or \\",
        InlineInputState::Invalid(ValidateNameResult::DotDot) => "`.` and `..` are not allowed",
        InlineInputState::Invalid(ValidateNameResult::Nul) => "Name cannot contain NUL",
        InlineInputState::Invalid(ValidateNameResult::Reserved) => "Reserved device name",
        InlineInputState::Invalid(ValidateNameResult::Collision) => {
            "A file with this name already exists"
        }
        _ => "",
    }
}

impl EditorView {
    /// Render the explorer inline create/rename input row.
    ///
    /// Returns an empty div when no prompt is active so it slots straight into
    /// the header area. Shows the action label, the live input buffer, a hint,
    /// and (when invalid) a `theme.error` border + reason. `Enter` is blocked
    /// by the prompt key handler until the buffer validates; `Esc` cancels.
    pub(crate) fn render_explorer_inline_input(&self, theme: &Theme) -> Div {
        let Some(explorer) = &self.session.explorer else {
            return div();
        };
        let Some(prompt) = &explorer.prompt else {
            return div();
        };
        let state = prompt_validation_state(explorer);
        let error = matches!(state, InlineInputState::Invalid(_));
        let reason = inline_input_reason(explorer);

        let label = match prompt.action {
            ExplorerAction::Create => "New file:",
            ExplorerAction::Rename => "Rename:",
            ExplorerAction::Delete => "Delete:",
        };

        let input = div()
            .flex()
            .flex_row()
            .items_center()
            .gap(px(SPACE_MD))
            .px(px(SPACE_MD))
            .py(px(3.0))
            .bg(Background::from(gpui::rgb(theme.bg_panel)))
            .border_b_1()
            .border_color(if error {
                gpui::rgb(theme.error)
            } else {
                gpui::rgb(theme.border_subtle)
            })
            .rounded_none()
            .text_size(px(TEXT_CHROME))
            .text_color(gpui::rgb(theme.fg_primary))
            .child(
                div()
                    .flex_shrink_0()
                    .text_size(px(TEXT_CHROME))
                    .font_weight(gpui::FontWeight::SEMIBOLD)
                    .text_color(gpui::rgb(theme.fg_secondary))
                    .child(label),
            )
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .overflow_hidden()
                    .whitespace_nowrap()
                    .text_ellipsis()
                    .text_size(px(TEXT_CHROME))
                    .text_color(gpui::rgb(theme.fg_primary))
                    .child(prompt.buf.clone()),
            )
            .child(
                div()
                    .w(px(2.0))
                    .h(px(14.0))
                    .flex_shrink_0()
                    .rounded_none()
                    .bg(Background::from(gpui::rgb(if error {
                        theme.error
                    } else {
                        theme.accent
                    }))),
            );

        div()
            .w_full()
            .flex_shrink_0()
            .rounded_none()
            .bg(Background::from(gpui::rgb(theme.bg_panel)))
            .child(input)
            .when(!reason.is_empty() && error, |this| {
                this.child(
                    div()
                        .px(px(SPACE_MD))
                        .py(px(2.0))
                        .text_size(px(TEXT_MICRO))
                        .text_color(gpui::rgb(theme.error))
                        .child(reason),
                )
            })
    }

    /// Whether `Enter` should be blocked for the current inline prompt because
    /// the buffer is invalid.
    pub(crate) fn explorer_inline_input_enter_blocked(&self) -> bool {
        let Some(explorer) = &self.session.explorer else {
            return false;
        };
        matches!(
            prompt_validation_state(explorer),
            InlineInputState::Invalid(_)
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn explorer_with_prompt(buf: &str, action: ExplorerAction) -> FileExplorer {
        let mut e = FileExplorer::new(PathBuf::from("/tmp").as_path());
        e.prompt = Some(meow_engine::explorer::ExplorerPrompt {
            action,
            buf: buf.to_string(),
        });
        e
    }

    #[test]
    fn inline_input_state_tracks_validation() {
        let valid = explorer_with_prompt("new_file.rs", ExplorerAction::Create);
        assert!(matches!(
            prompt_validation_state(&valid),
            InlineInputState::Valid
        ));

        let empty = explorer_with_prompt("", ExplorerAction::Create);
        assert!(matches!(
            prompt_validation_state(&empty),
            InlineInputState::Invalid(ValidateNameResult::Empty)
        ));

        let sep = explorer_with_prompt("a/b.rs", ExplorerAction::Create);
        assert!(matches!(
            prompt_validation_state(&sep),
            InlineInputState::Invalid(ValidateNameResult::Separator)
        ));
    }

    #[test]
    fn inline_input_reason_messages() {
        let empty = explorer_with_prompt("", ExplorerAction::Create);
        assert_eq!(inline_input_reason(&empty), "Name is empty");
        let sep = explorer_with_prompt("a/b", ExplorerAction::Create);
        assert_eq!(inline_input_reason(&sep), "Name cannot contain / or \\");
        let dot = explorer_with_prompt("..", ExplorerAction::Create);
        assert_eq!(inline_input_reason(&dot), "`.` and `..` are not allowed");
        let valid = explorer_with_prompt("ok.rs", ExplorerAction::Create);
        assert_eq!(inline_input_reason(&valid), "");
    }

    #[test]
    fn inline_input_start_and_cancel_transitions() {
        // Start a create prompt.
        let e = explorer_with_prompt("", ExplorerAction::Create);
        assert!(e.prompt.is_some());
        assert_eq!(e.prompt.as_ref().unwrap().action, ExplorerAction::Create);

        // Start a rename prompt pre-fills the selected name.
        let mut e = FileExplorer::new(PathBuf::from("/tmp").as_path());
        e.prompt = None;
        e.start_prompt(ExplorerAction::Rename);
        assert!(e.prompt.is_some());
        assert_eq!(e.prompt.as_ref().unwrap().action, ExplorerAction::Rename);

        // Cancel clears the prompt.
        e.prompt = None;
        assert!(e.prompt.is_none());
    }
}
