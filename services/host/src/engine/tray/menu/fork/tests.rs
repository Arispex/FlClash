use std::collections::BTreeMap;

use super::*;
use crate::engine::tray::groups::ShownGroup;

fn look(language: &str) -> Look<'static> {
    Look {
        texts: Texts::of(language),
        is_running: false,
        paused_in: None,
        mode: "global",
        shows_speed: false,
        is_monochrome: false,
        tun: false,
        system_proxy: false,
        auto_launch: None,
        shortcuts: BTreeMap::from([(Action::RuleMode, "⌘R".into())]),
        groups: vec![],
    }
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
            ],
            is_cut: false,
            size: 4,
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
        ]
    );
}

#[test]
fn every_language_of_the_app_has_its_own_words() {
    let english = words("en").show_window;
    for language in ["es", "fr", "ja", "ko", "ru", "zh"] {
        assert_eq!(Texts::of(language).language, language);
        assert_ne!(words(language).show_window, english, "{language}");
    }
}
