//! What the tray shows, and what each of its items does.

pub(super) mod fork;

use std::collections::{BTreeMap, HashMap};

use super::groups::ShownGroup;
use crate::desktop::tray::{TrayExtra, TrayItem, TrayItemKind};
use crate::engine::actions::Action;
use crate::engine::texts::Texts;
use crate::on_demand::{Kind, Network};

const FIRST_ID: u32 = 1024;
const TIMED_OUT: i32 = -1;

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub(in crate::engine) enum Command {
    Act(Action),
    StartAtLogin(bool),
    Pick { group: String, proxy: String },
    TestGroup(String),
    Show,
    ShowProxies,
    KeepRunning,
}

pub(super) struct Look<'a> {
    pub texts: &'a Texts,
    pub is_running: bool,
    /// Where the run is paused, None inside while there is no network.
    pub paused_in: Option<Option<&'a Network>>,
    pub mode: &'a str,
    pub tun: bool,
    pub system_proxy: bool,
    /// None where the system cannot do it.
    pub auto_launch: Option<bool>,
    pub shortcuts: BTreeMap<Action, String>,
    pub groups: Vec<ShownGroup>,
}

/// A command keeps its id for good: the menu may be rebuilt while the user has it
/// open, and a click then comes from the one before.
#[derive(Default)]
pub(super) struct Menu {
    commands: Vec<Command>,
    ids: HashMap<Command, u32>,
}

impl Menu {
    pub fn command(&self, id: u32) -> Option<Command> {
        let index = id.checked_sub(FIRST_ID)?;
        self.commands.get(index as usize).cloned()
    }

    fn id(&mut self, command: Command) -> u32 {
        if let Some(id) = self.ids.get(&command) {
            return *id;
        }
        let id = FIRST_ID + self.commands.len() as u32;
        self.commands.push(command.clone());
        self.ids.insert(command, id);
        id
    }

    fn item(&mut self, kind: TrayItemKind, label: &str, command: Option<Command>) -> TrayItem {
        TrayItem {
            id: command.map_or(0, |command| self.id(command)),
            kind,
            label: label.into(),
            detail: None,
            checked: false,
            items: vec![],
            extra: TrayExtra::default(),
        }
    }

    fn separator(&mut self) -> TrayItem {
        self.item(TrayItemKind::Separator, "", None)
    }

    fn action(&mut self, label: &str, command: Command) -> TrayItem {
        self.item(TrayItemKind::Action, label, Some(command))
    }

    fn checkbox(&mut self, label: &str, checked: bool, command: Command) -> TrayItem {
        TrayItem {
            checked,
            ..self.item(TrayItemKind::Checkbox, label, Some(command))
        }
    }

    pub fn items(&mut self, look: Look) -> Vec<TrayItem> {
        let texts = look.texts;
        let hint = |action, item: TrayItem| TrayItem {
            detail: look.shortcuts.get(&action).cloned(),
            ..item
        };
        let act = Command::Act;
        let running = if look.is_running {
            texts.stop
        } else {
            texts.start
        };
        let is_macos = cfg!(target_os = "macos");
        let mut items = vec![];
        if let Some(network) = look.paused_in {
            items.push(self.action(&paused(texts, network), Command::Show));
            if network.is_some_and(Network::has_name) {
                items.push(self.action(texts.keep_running, Command::KeepRunning));
            }
            items.push(self.separator());
        }
        let words = fork::words(texts.language);
        let (show, copy) = match is_macos {
            true => (words.show_window, words.copy_command),
            false => (texts.show, texts.copy_env),
        };
        items.push(hint(Action::View, self.action(show, Command::Show)));
        if is_macos {
            items.push(self.separator());
        }
        let mut start = self.checkbox(running, false, act(Action::Start));
        start.extra.stays_open = true;
        items.push(hint(Action::Start, start));
        items.push(self.separator());
        let modes = [
            ("rule", texts.rule, Action::RuleMode),
            ("global", texts.global, Action::GlobalMode),
            ("direct", texts.direct, Action::DirectMode),
        ];
        if is_macos {
            items.push(self.modes(&look));
        } else {
            items.extend(modes.map(|(mode, label, action)| {
                let item = self.checkbox(label, look.mode == mode, act(action));
                hint(action, item)
            }));
        }
        items.push(self.separator());
        if !look.groups.is_empty() {
            let groups = look.groups.iter();
            items.extend(groups.map(|group| self.group(texts, group)));
            items.push(self.separator());
        }
        if is_macos {
            items.extend(self.clients(words.clients));
        }
        if look.is_running || is_macos {
            let tun = self.checkbox(texts.tun, look.tun, act(Action::Tun));
            let proxy = self.checkbox(texts.system_proxy, look.system_proxy, act(Action::Proxy));
            let mut section = [hint(Action::Proxy, proxy), hint(Action::Tun, tun)];
            for item in &mut section {
                item.extra.is_hidden = !look.is_running;
            }
            items.extend(section);
        }
        if look.is_running && !is_macos {
            items.push(self.separator());
        }
        if let Some(is_on) = look.auto_launch {
            let auto_launch = Command::StartAtLogin(!is_on);
            items.push(self.checkbox(texts.auto_launch, is_on, auto_launch));
        }
        let copy = self.action(copy, act(Action::CopyEnv));
        items.extend([hint(Action::CopyEnv, copy), self.separator()]);
        items.push(hint(
            Action::Exit,
            self.action(texts.exit, act(Action::Exit)),
        ));
        items
    }

    fn group(&mut self, texts: &Texts, group: &ShownGroup) -> TrayItem {
        let submenu = self.item(TrayItemKind::Submenu, &group.name, None);
        let mut items = vec![self.group_test(texts, &group.name), self.separator()];
        for (proxy, delay) in &group.members {
            let pick = Command::Pick {
                group: group.name.clone(),
                proxy: proxy.clone(),
            };
            items.push(TrayItem {
                extra: TrayExtra {
                    badge: Some(fork::delay_badge(texts, *delay)),
                    ..TrayExtra::default()
                },
                ..self.checkbox(proxy, *proxy == group.selected, pick)
            });
        }
        if group.is_cut {
            let label = texts.view_all.replace("{count}", &group.size.to_string());
            items.extend([self.separator(), self.action(&label, Command::ShowProxies)]);
        }
        TrayItem {
            detail: Some(group.selected.clone()),
            items,
            ..submenu
        }
    }
}

fn paused(texts: &Texts, network: Option<&Network>) -> String {
    let name = network.and_then(|network| match network.kind {
        Kind::Wifi => Some(network.ssid.as_deref().unwrap_or(texts.other_wifi)),
        Kind::Cellular => Some(texts.cellular),
        Kind::Ethernet => Some(texts.wired),
        Kind::Other => None,
    });
    let on = |name| texts.paused_on.replace("{network}", name);
    name.map_or_else(|| texts.suspended.into(), on)
}

fn delay_text(texts: &Texts, delay: Option<i32>) -> Option<String> {
    Some(match delay? {
        delay if delay > 0 => delay.to_string(),
        TIMED_OUT => texts.timed_out.into(),
        _ => texts.delay_failed.into(),
    })
}
