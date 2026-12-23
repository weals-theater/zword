//! Integration tests use their own process so the desktop can select its
//! locale at startup without changing the defaults for library tests.
//! Run with ZWORD_LANG=ru and ZWORD_LANG=en to exercise both languages.

use serde_json::json;
use zword_gui::{
    i18n,
    mcp::{
        calls::CallDirection,
        diff::DiffList,
        tools::{Decompilation, Status},
        types::{TypeFilter, TypesQuery},
    },
    menu::{Command, MenuState, build, items},
    theme::{self, fonts, text},
    views::{
        find::Summary,
        hex::{DataFacts, Target, parse_target},
        inspection::{DetailPanel, shown_panels},
        pseudocode::{PseudoContext, function_copy},
    },
};

#[test]
fn menu_actions_keep_their_ids_in_both_layouts() {
    i18n::init();
    let (file, open, refs) = if i18n::russian() {
        ("Файл", "Открыть…", "Ссылки")
    } else {
        ("File", "Open…", "References")
    };
    assert_eq!(Command::Open.label(), open);
    assert_eq!(
        Command::Panel(DetailPanel::References).id(),
        "panel:References"
    );
    let panels = shown_panels(DetailPanel::References, &[DetailPanel::Hir]);
    assert!(panels.contains(&(DetailPanel::References, refs)));
    for (panel, label) in panels {
        assert_eq!(Command::Panel(panel).label(), label);
    }
    for mac in [true, false] {
        let menus = build(&MenuState {
            mac,
            ..Default::default()
        });
        assert!(menus.iter().any(|menu| menu.title == file));
        for item in items(&menus) {
            assert_eq!(Command::from_id(&item.command.id()), Some(item.command));
        }
    }
}

#[test]
fn translated_labels_leave_requests_and_binary_contents_intact() {
    i18n::init();
    assert_eq!(CallDirection::Incoming.tool(), "callers");
    assert_eq!(CallDirection::Outgoing.tool(), "callees");
    assert_eq!(DiffList::Changed.view(), "changed");
    let query = TypesQuery {
        filter: TypeFilter::Structs,
        query: "File".into(),
    };
    let args = query.arguments("sample", 0);
    assert_eq!(args["kind"], "struct");
    assert_eq!(args["query"], "File");
    assert_eq!(parse_target("off 0x20"), Ok(Target::Offset(32)));

    let facts = DataFacts::parse(&json!({
        "status": "partial", "mapped": true,
        "symbol": { "name": "Address" },
        "pointee": { "kind": "c_string", "text": "Open" },
        "bytes": { "hex": "4f70656e00" }
    }))
    .unwrap();
    assert!(facts.partial);
    assert_eq!(facts.symbol.as_deref(), Some("Address"));
    assert_eq!(facts.bytes.as_deref(), Some("4f 70 65 6e 00"));
    assert_eq!(
        facts.value.as_deref(),
        Some(if i18n::russian() {
            "Текст «Open»"
        } else {
            "Text \"Open\""
        })
    );

    let line = r#"return Open("File");"#;
    let d = Decompilation::parse(&json!({"status": "complete", "lines": [line]}));
    assert_eq!(d.status, Status::Complete);
    let row = zword_gui::views::pseudocode::status_row(&d, None).unwrap();
    assert_eq!(
        row.text,
        if i18n::russian() {
            "Псевдокод готов"
        } else {
            "Pseudocode complete"
        }
    );
    let (code, notice) = function_copy(0x10, &d, &PseudoContext::default()).unwrap();
    assert_eq!(code, line);
    if i18n::russian() {
        assert_eq!(notice, "Скопировано из sub_10 — 1 строка");
        assert_eq!(Summary::default().label(), "Нет совпадений");
        assert_eq!(text::counted(22, "function", "functions"), "22 функции");
    } else {
        assert_eq!(notice, "Copied sub_10: 1 line");
        assert_eq!(Summary::default().label(), "No matches");
        assert_eq!(text::counted(22, "function", "functions"), "22 functions");
    }
}

#[test]
fn all_desktop_fonts_cover_the_russian_alphabet() {
    let ctx = egui::Context::default();
    theme::install(&ctx);
    let mut output = ctx.run_ui(Default::default(), |_| {});
    output.textures_delta.clear();
    ctx.fonts_mut(|fonts| {
        for font in [
            fonts::ui(),
            fonts::header(),
            fonts::code_meta(),
            fonts::title(),
        ] {
            for ch in ('А'..='я').chain(['Ё', 'ё', '«', '»']) {
                assert!(fonts.has_glyph(&font, ch), "{ch} in {font:?}");
            }
        }
    });
}
