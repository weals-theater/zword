// theme-lint: 0
//! UI language is fixed at startup. Only translate presentation strings, never
//! binary contents, MCP keys, saved IDs or text supplied by the user.

use std::sync::OnceLock;

static RUSSIAN: OnceLock<bool> = OnceLock::new();

fn is_russian(language: Option<&str>) -> bool {
    language.is_none_or(|lang| {
        lang.split(['_', '-', '.', '@'])
            .next()
            .is_some_and(|s| s.eq_ignore_ascii_case("ru"))
    })
}

/// Called by the desktop executable before creating windows or worker threads.
/// Library consumers that don't opt in keep the original English UI.
pub fn init() {
    RUSSIAN.get_or_init(|| is_russian(std::env::var("ZWORD_LANG").ok().as_deref()));
}

pub fn russian() -> bool {
    RUSSIAN.get().copied().unwrap_or(false)
}

#[macro_export]
macro_rules! tr {
    ($en:expr, $ru:expr $(,)?) => {
        if $crate::i18n::russian() { $ru } else { $en }
    };
}

/// Check the formatting arguments of both translations at compile time.
/// Both branches expand with the same arguments, but only one is evaluated.
#[macro_export]
macro_rules! tr_format {
    ($en:literal, $ru:literal $(, $($args:tt)*)?) => {
        if $crate::i18n::russian() {
            format!($ru $(, $($args)*)?)
        } else {
            format!($en $(, $($args)*)?)
        }
    };
}

pub(crate) fn counted_noun(n: usize, word: &str) -> Option<&'static str> {
    let forms = match word {
        "added function" => [
            "добавленная функция",
            "добавленные функции",
            "добавленных функций",
        ],
        "agent" => ["агент", "агента", "агентов"],
        "agent edit" => ["правка агента", "правки агента", "правок агента"],
        "ambiguous group" => ["спорная группа", "спорные группы", "спорных групп"],
        "annotation" => ["аннотация", "аннотации", "аннотаций"],
        "argument" => ["аргумент", "аргумента", "аргументов"],
        "artifact" => ["объект", "объекта", "объектов"],
        "author" => ["автор", "автора", "авторов"],
        "block" => ["блок", "блока", "блоков"],
        "bookmark or note" => [
            "закладка или заметка",
            "закладки или заметки",
            "закладок или заметок",
        ],
        "byte" => ["байт", "байта", "байт"],
        "call" => ["вызов", "вызова", "вызовов"],
        "call site" => ["место вызова", "места вызова", "мест вызова"],
        "callee" => [
            "вызываемая функция",
            "вызываемые функции",
            "вызываемых функций",
        ],
        "caller" => [
            "вызывающая функция",
            "вызывающие функции",
            "вызывающих функций",
        ],
        "change" => ["изменение", "изменения", "изменений"],
        "changed pair" => ["изменённая пара", "изменённые пары", "изменённых пар"],
        "class" => ["класс", "класса", "классов"],
        "client" => ["клиент", "клиента", "клиентов"],
        "code address" => ["адрес кода", "адреса кода", "адресов кода"],
        "edge" => ["ребро", "ребра", "рёбер"],
        "effect" => ["эффект", "эффекта", "эффектов"],
        "entry" => ["запись", "записи", "записей"],
        "error" => ["ошибка", "ошибки", "ошибок"],
        "executable byte" => ["байт кода", "байта кода", "байт кода"],
        "export" => ["экспорт", "экспорта", "экспортов"],
        "external link" => ["внешняя ссылка", "внешние ссылки", "внешних ссылок"],
        "field" => ["поле", "поля", "полей"],
        "file" => ["файл", "файла", "файлов"],
        "function" => ["функция", "функции", "функций"],
        "global" => [
            "глобальная переменная",
            "глобальные переменные",
            "глобальных переменных",
        ],
        "graph warning" => [
            "предупреждение графа",
            "предупреждения графа",
            "предупреждений графа",
        ],
        "identical pair" => ["одинаковая пара", "одинаковые пары", "одинаковых пар"],
        "import" => ["импорт", "импорта", "импортов"],
        "instruction" => ["инструкция", "инструкции", "инструкций"],
        "ivar" => ["поле объекта", "поля объекта", "полей объекта"],
        "line" | "row" | "string" => ["строка", "строки", "строк"],
        "log line" => ["строка журнала", "строки журнала", "строк журнала"],
        "method" => ["метод", "метода", "методов"],
        "more warning" => [
            "доп. предупреждение",
            "доп. предупреждения",
            "доп. предупреждений",
        ],
        "other" => ["другой", "других", "других"],
        "phi" => ["φ-функция", "φ-функции", "φ-функций"],
        "read" => ["чтение", "чтения", "чтений"],
        "reference" => ["ссылка", "ссылки", "ссылок"],
        "relocation site" => ["место релокации", "места релокации", "мест релокации"],
        "removed function" => [
            "удалённая функция",
            "удалённые функции",
            "удалённых функций",
        ],
        "repeat" => ["повтор", "повтора", "повторов"],
        "session" => ["сеанс", "сеанса", "сеансов"],
        "site" => ["место", "места", "мест"],
        "slot" => ["слот", "слота", "слотов"],
        "statement" => ["оператор", "оператора", "операторов"],
        "tab engine" => ["движок вкладки", "движка вкладок", "движков вкладок"],
        "tab" => ["вкладка", "вкладки", "вкладок"],
        "target" => ["цель", "цели", "целей"],
        "token" => ["токен", "токена", "токенов"],
        "type" => ["тип", "типа", "типов"],
        "value" => ["значение", "значения", "значений"],
        "variable" => ["переменная", "переменные", "переменных"],
        "vtable entry" => ["запись vtable", "записи vtable", "записей vtable"],
        "vtable" => ["таблица vtable", "таблицы vtable", "таблиц vtable"],
        "warning" => ["предупреждение", "предупреждения", "предупреждений"],
        "write" => ["запись", "записи", "записей"],
        _ => return None,
    };
    Some(match (n % 100, n % 10) {
        (11..=14, _) => forms[2],
        (_, 1) => forms[0],
        (_, 2..=4) => forms[1],
        _ => forms[2],
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn locale_selection() {
        assert!(is_russian(None));
        for s in ["ru", "RU", "ru_RU.UTF-8", "ru-RU"] {
            assert!(is_russian(Some(s)));
        }
        for s in ["en", "en-US", "rush", "de", ""] {
            assert!(!is_russian(Some(s)));
        }
    }

    #[test]
    fn russian_plurals() {
        for (n, expected) in [
            (0, "функций"),
            (1, "функция"),
            (2, "функции"),
            (5, "функций"),
            (11, "функций"),
            (14, "функций"),
            (21, "функция"),
            (24, "функции"),
            (111, "функций"),
            (112, "функций"),
            (123, "функции"),
        ] {
            assert_eq!(counted_noun(n, "function"), Some(expected));
        }
        assert_eq!(counted_noun(2, "unknown"), None);
    }
}
