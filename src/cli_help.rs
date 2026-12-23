//! Localize human-readable help only. The real parser, validation errors,
//! command names, JSON output and MCP protocol always use the upstream schema.

use std::io::Write;

use clap::error::ErrorKind;
use clap::{Arg, Command};

use crate::help_catalog;

fn russian(language: Option<&str>) -> bool {
    // Keep this rule in sync with the standalone desktop workspace (gui/src/i18n.rs).
    language.is_none_or(|lang| {
        lang.split(['_', '-', '.', '@'])
            .next()
            .is_some_and(|s| s.eq_ignore_ascii_case("ru"))
    })
}

/// Only after clap has decided to display help, rerender that request using
/// translated metadata. Normal requests never construct a second command tree.
pub(crate) fn exit<I, T>(error: clap::Error, command: impl FnOnce() -> Command, args: I) -> !
where
    I: IntoIterator<Item = T>,
    T: Into<std::ffi::OsString> + Clone,
{
    if matches!(
        error.kind(),
        ErrorKind::DisplayHelp | ErrorKind::DisplayHelpOnMissingArgumentOrSubcommand
    ) && russian(std::env::var("ZWORD_LANG").ok().as_deref())
        && let Err(help) = localize(command()).try_get_matches_from(args)
        && help.kind() == error.kind()
    {
        let text = headings(&help.render().to_string());
        // Keep clap's stream, exit status and handling of a closed pipe.
        if error.use_stderr() {
            let _ = std::io::stderr().lock().write_all(text.as_bytes());
        } else {
            let _ = std::io::stdout().lock().write_all(text.as_bytes());
        }
        std::process::exit(error.exit_code());
    }
    error.exit()
}

fn localize(mut command: Command) -> Command {
    let name = command.get_name().to_owned();
    if let Some(about) = help_catalog::about(&name) {
        command = command.about(about);
    }
    if command.get_after_help().is_some() {
        command = command.after_help(help_catalog::AFTER_HELP);
    }
    command
        .mut_args(|arg| {
            let key = argument_key(&arg);
            match help_catalog::argument(&name, &key) {
                Some(help) => arg.help(help),
                None => arg,
            }
        })
        .mut_subcommands(localize)
}

fn argument_key(arg: &Arg) -> String {
    arg.get_long()
        .map_or_else(|| arg.get_id().as_str().replace('_', "-"), str::to_owned)
}

// Clap supplies the fixed headings, help and version messages itself.
// Machine-readable values and the names of every flag stay unchanged.
fn headings(text: &str) -> String {
    let mut translated = text
        .replace("Usage:", "Использование:")
        .replace("Commands:", "Команды:")
        .replace("Options:", "Параметры:")
        .replace("Arguments:", "Аргументы:")
        .replace("Possible values:", "Допустимые значения:")
        .replace("[default:", "[по умолчанию:")
        .replace("[possible values:", "[допустимые значения:")
        .replace("[OPTIONS]", "[ПАРАМЕТРЫ]")
        .replace("<COMMAND>", "<КОМАНДА>")
        .replace("[COMMAND]", "[КОМАНДА]")
        .replace(
            "Print this message or the help of the given subcommand(s)",
            "Показать общую справку или справку по команде",
        )
        .replace(
            "Print help for the subcommand(s)",
            "Показать справку по команде",
        )
        .replace(
            "Print help (see a summary with '-h')",
            "Показать справку (краткая версия — -h)",
        )
        .replace(
            "Print help (see more with '--help')",
            "Показать справку (подробная версия — --help)",
        )
        .replace("Print help", "Показать справку")
        .replace("Print version", "Показать версию");

    // clap derives these descriptions from ValueEnum, independently of
    // Arg::help. Keep the typed value parsers intact.
    if translated.contains("Допустимые значения:") {
        for (original, translation) in help_catalog::VALUE_HELP {
            translated = translated.replace(original, translation);
        }
    }
    translated
}

#[cfg(test)]
mod tests {
    use super::*;
    use clap::CommandFactory;

    #[test]
    fn language_selection() {
        assert!(russian(None));
        for value in [
            "ru",
            "RU",
            "ru_RU.UTF-8",
            "Ru-rU",
            "ru_RU",
            "ru@custom",
            "ru-KZ",
        ] {
            assert!(russian(Some(value)), "{value}");
        }
        for value in ["en", "en_US.UTF-8", "", "ruby", "fr-FR"] {
            assert!(!russian(Some(value)), "{value}");
        }
    }

    #[test]
    fn all_visible_commands_and_arguments_have_translations() {
        fn check(command: &Command) {
            let name = command.get_name();
            assert!(
                help_catalog::about(name).is_some(),
                "missing command {name}"
            );
            for arg in command.get_arguments().filter(|arg| !arg.is_hide_set()) {
                let key = argument_key(arg);
                assert!(
                    help_catalog::argument(name, &key).is_some(),
                    "missing {name} {key}"
                );
                for value in arg.get_possible_values() {
                    if let Some(help) = value.get_help() {
                        let text = help.to_string();
                        assert!(
                            help_catalog::VALUE_HELP.iter().any(|&(key, _)| key == text),
                            "missing {name} {key} value {text}"
                        );
                    }
                }
            }
            for child in command.get_subcommands().filter(|c| !c.is_hide_set()) {
                check(child);
            }
        }

        // Cli::command requires a larger stack for debug builds.
        std::thread::Builder::new()
            .stack_size(8 << 20)
            .spawn(|| check(&crate::Cli::command()))
            .unwrap()
            .join()
            .unwrap();
    }
}
