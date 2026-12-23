// theme-lint: 0
//! Command labels shown on buttons, in one place, so a command reads the
//! same in the toolbar, the heading, panels and the menus. Title Case;
//! "…" marks a command that asks for more before it runs.
//!
//! These constants are stable English labels. Resolve them with [`localized`]
//! for panels as well as [`crate::menu::Command::label`].

pub const BACK: &str = "Back";
pub const FORWARD: &str = "Forward";
pub const GO_TO: &str = "Go to Address…";
pub const QUICK_OPEN: &str = "Quick Open…";
pub const ANALYZE: &str = "Analyze";
pub const RESUME_ANALYSIS: &str = "Resume Analysis";
pub const RETRY_ANALYSIS: &str = "Retry Analysis";
pub const CANCEL_ANALYSIS: &str = "Cancel Analysis";
pub const DETAILS: &str = "Details";
pub const ANNOTATE: &str = "Annotate…";
pub const ASK_AGENT: &str = "Ask Agent";
pub const RESTORE_PREVIOUS: &str = "Restore Previous";
pub const VIEW_BYTES: &str = "View Bytes";
pub const HIDE_BYTES: &str = "Hide Bytes";
pub const SHOW_LOG: &str = "Show Log";
pub const CLOSE_TAB: &str = "Close Tab";

/// Window title, kept independent of the persistent application ID.
pub fn window_title() -> &'static str {
    tr!(
        crate::paths::TITLE,
        concat!(
            "Zword ",
            env!("CARGO_PKG_VERSION"),
            " — предварительная версия"
        )
    )
}

/// Localize shared actions without changing their stable label constants.
pub fn localized(label: &str) -> &str {
    if !crate::i18n::russian() {
        return label;
    }
    match label {
        BACK => "Назад",
        FORWARD => "Вперёд",
        GO_TO => "Перейти к адресу…",
        QUICK_OPEN => "Быстрый переход…",
        ANALYZE => "Анализировать",
        CANCEL_ANALYSIS => "Отменить анализ",
        ANNOTATE => "Аннотация…",
        ASK_AGENT => "Спросить агента",
        SHOW_LOG => "Показать журнал",
        CLOSE_TAB => "Закрыть вкладку",
        RESUME_ANALYSIS => "Продолжить анализ",
        RETRY_ANALYSIS => "Повторить анализ",
        DETAILS => "Подробности",
        RESTORE_PREVIOUS => "Вернуть предыдущее",
        VIEW_BYTES => "Показать байты",
        HIDE_BYTES => "Скрыть байты",
        _ => label,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn labels_are_title_case_with_real_ellipses() {
        for label in [
            BACK,
            FORWARD,
            GO_TO,
            QUICK_OPEN,
            ANALYZE,
            RESUME_ANALYSIS,
            RETRY_ANALYSIS,
            CANCEL_ANALYSIS,
            DETAILS,
            ANNOTATE,
            ASK_AGENT,
            RESTORE_PREVIOUS,
            VIEW_BYTES,
            HIDE_BYTES,
            SHOW_LOG,
            CLOSE_TAB,
        ] {
            assert!(!label.contains("..."), "{label}");
            for word in label.split_whitespace() {
                // Short joining words stay lower case ("Go to Address…").
                if matches!(word, "to" | "in" | "of") {
                    continue;
                }
                assert!(
                    word.chars().next().is_some_and(char::is_uppercase),
                    "{label}"
                );
            }
        }
    }
}
