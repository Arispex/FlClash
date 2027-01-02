use std::collections::BTreeMap;

use super::*;
use crate::engine::tray::groups::ShownGroup;

fn look(language: &str) -> Look<'static> {
    Look {
        texts: Texts::of(language),
        is_running: false,
        paused_in: None,
        mode: "global",
        tun: false,
        system_proxy: false,
        auto_launch: None,
        shortcuts: BTreeMap::from([(Action::RuleMode, "⌘R".into())]),
        groups: vec![],
    }
}

#[test]
fn starting_and_stopping_are_one_item_that_leaves_the_menu_open() {
    let mut menu = Menu::default();
    let mut shown = |is_running| {
        let look = Look {
            is_running,
            ..look("en")
        };
        let mut items = menu.items(look).into_iter();
        items.find(|item| item.extra.stays_open).unwrap()
    };
    let (start, stop) = (shown(false), shown(true));
    assert_eq!([&*start.label, &*stop.label], ["Start", "Stop"]);
    assert_eq!(start.id, stop.id);
}

#[test]
fn what_needs_a_run_is_there_but_hidden_without_one() {
    let hidden = |is_running| {
        let look = Look {
            is_running,
            ..look("en")
        };
        let items = Menu::default().items(look).into_iter();
        let hidden = items.filter(|item| item.extra.is_hidden && !item.extra.is_client);
        hidden.map(|item| item.label).collect::<Vec<_>>()
    };
    assert_eq!(hidden(false), ["System proxy", "TUN"]);
    assert!(hidden(true).is_empty());
}

#[test]
fn the_modes_are_in_a_submenu_that_says_which_is_on() {
    let item = Menu::default().modes(&look("zh"));
    assert_eq!(item.label, "出站模式");
    assert_eq!(item.extra.badge.unwrap().text, "G");
    let modes = item.items.iter();
    let modes: Vec<_> = modes
        .filter(|item| item.kind == TrayItemKind::Checkbox)
        .map(|item| (item.label.as_str(), item.checked, item.detail.as_deref()))
        .collect();
    let shortcut = Some("⌘R");
    let expected = [
        ("规则", false, shortcut),
        ("全局", true, None),
        ("直连", false, None),
    ];
    assert_eq!(modes, expected);
}

#[test]
fn a_group_shows_its_node_and_tests_its_own_members() {
    let mut menu = Menu::default();
    let item = menu.group(
        Texts::of("en"),
        &ShownGroup {
            name: "Proxy".into(),
            selected: "One".into(),
            members: vec![
                ("One".into(), Some(45)),
                ("Two".into(), Some(600)),
                ("Three".into(), Some(-1)),
                ("Four".into(), None),
                ("Five".into(), Some(TESTING)),
            ],
            is_cut: false,
            size: 5,
        },
    );
    assert_eq!(item.detail.as_deref(), Some("One"));
    let test = &item.items[0];
    assert!(test.extra.stays_open);
    assert_eq!(
        menu.command(test.id),
        Some(Command::TestGroup("Proxy".into()))
    );
    let badges = item
        .items
        .iter()
        .filter_map(|item| item.extra.badge.clone());
    let badges: Vec<_> = badges.map(|badge| (badge.text, badge.tone)).collect();
    let badge = |text: &str, tone| (text.to_owned(), tone);
    assert_eq!(
        badges,
        [
            badge("45 ms", TrayTone::Green),
            badge("600 ms", TrayTone::Orange),
            badge("Timeout", TrayTone::Red),
            badge("", TrayTone::Red),
            badge("…", TrayTone::Gray),
        ]
    );
}

#[test]
fn every_language_of_the_app_has_its_own_words() {
    let english = words("en");
    for language in ["es", "fr", "ja", "ko", "ru", "zh"] {
        assert_eq!(Texts::of(language).language, language);
        let words = words(language);
        assert_ne!(words.show_window, english.show_window, "{language}");
        assert_ne!(words.copy_command, english.copy_command, "{language}");
    }
}
