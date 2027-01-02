use std::sync::Arc;
use std::time::Duration;

use concord_common::sync::lock;
use serde_json::json;
use tokio::sync::watch;
use tokio::time::sleep;

use super::control::{app_with, App};
use super::hotkeys::asked;
use super::sources::rows;
use crate::desktop::tests::Fake;
use crate::desktop::tray::{TrayItem, TrayStatus};
use crate::engine::tray::start;
use crate::run::status::{Status, Takeover};
use crate::run::tests::core::until;

const SHOW: &str = match cfg!(target_os = "macos") {
    true => "Show main window",
    false => "Show",
};
const KEPT: &str = match cfg!(target_os = "macos") {
    true => "Rule",
    false => "Auto launch",
};

struct Desk {
    app: App,
    system: Arc<Fake>,
}

async fn desk(developer_build: bool) -> Desk {
    let app = app_with(&rows(), developer_build, || {}).await;
    app.edit("/patchClashConfig/tun/enable", json!(false)).await;
    let desk = Desk {
        app,
        system: Arc::default(),
    };
    desk.show().await;
    desk
}

fn find(items: &[TrayItem], label: &str) -> Option<TrayItem> {
    let mut all = items
        .iter()
        .flat_map(|item| [item].into_iter().chain(&item.items));
    all.find(|item| item.label == label && !item.extra.is_hidden)
        .cloned()
}

impl Desk {
    async fn show(&self) {
        let (_, refused) = watch::channel(Default::default());
        let (_, at_login) = watch::channel(None);
        let system = self.system.clone();
        start(&self.app.engine, system, "id".into(), refused, at_login);
        until(|| lock(&self.system.tray).is_some()).await;
    }

    fn item(&self, label: &str) -> Option<TrayItem> {
        find(&lock(&self.system.tray).as_ref()?.menu, label)
    }

    fn status(&self) -> Option<TrayStatus> {
        Some(lock(&self.system.tray).as_ref()?.image.status)
    }

    async fn choose(&self, label: &str) {
        until(|| self.item(label).is_some()).await;
        self.system.click(self.item(label).unwrap().id);
    }
}

#[tokio::test]
async fn the_tray_shows_the_run_and_speaks_the_language_of_the_app() {
    let desk = desk(false).await;
    assert_eq!(desk.status(), Some(TrayStatus::Stopped));
    assert!(desk.item("Start").is_some() && desk.item("TUN").is_none());
    let observed = json!({"startedAt": 7});
    desk.app.call("run.observed", observed).await.unwrap();
    until(|| desk.status() == Some(TrayStatus::Running)).await;
    assert!(desk.item("Stop").is_some() && !desk.item("TUN").unwrap().checked);
    desk.app
        .edit("/patchClashConfig/tun/enable", json!(true))
        .await;
    until(|| desk.status() == Some(TrayStatus::Tun)).await;
    assert!(desk.item("TUN").unwrap().checked);

    let system = json!({"language": "zh-Hans-CN"});
    desk.app.call("ui.language", system).await.unwrap();
    until(|| desk.item("停止").is_some()).await;
    desk.app.edit("/appSettingProps/locale", json!("ja")).await;
    until(|| desk.item("終了").is_some()).await;
}

#[tokio::test]
async fn an_item_does_what_it_says() {
    let desk = desk(true).await;
    let (_, mut requests) = desk.app.engine.open("ui.watch").unwrap();
    assert_eq!(desk.status(), Some(TrayStatus::Developer));
    desk.choose("Global").await;
    until(|| desk.item("Global").is_some_and(|item| item.checked)).await;
    assert_eq!(desk.app.setting("/patchClashConfig/mode"), "global");
    let letter = lock(&desk.system.tray).as_ref().unwrap().image.letter;
    assert_eq!(letter, cfg!(target_os = "macos").then_some('G'));
    let of_the_open_menu = desk.item(KEPT).unwrap();
    desk.choose("Start").await;
    until(|| desk.app.status().running && desk.item("TUN").is_some()).await;
    desk.system.click(of_the_open_menu.id);
    until(|| desk.item(KEPT).is_some_and(|item| item.checked)).await;
    desk.choose(SHOW).await;
    assert_eq!(asked(&mut requests).await, "show_window");
    desk.choose("Exit").await;
    assert_eq!(asked(&mut requests).await, "exit");
    assert_eq!(*lock(&desk.system.yielded), 2);
}

#[cfg(target_os = "macos")]
#[tokio::test]
async fn the_icon_is_dim_unless_the_traffic_of_the_system_comes_in() {
    let desk = desk(false).await;
    let is_dim = || lock(&desk.system.tray).as_ref().unwrap().image.is_dim;
    let edit = |change: fn(&mut Status)| desk.app.engine.core.run().shown().edit(change);
    let failed = || Takeover::Failed {
        why: Default::default(),
    };
    assert!(is_dim(), "nothing runs");
    edit(|status| {
        status.running = true;
        status.started_at = Some(7);
        status.tun = Takeover::On;
    });
    until(|| !is_dim()).await;
    edit(|status| status.suspended = true);
    until(is_dim).await;
    edit(|status| status.suspended = false);
    until(|| !is_dim()).await;
    desk.app
        .engine
        .core
        .run()
        .shown()
        .edit(|status| status.tun = failed());
    until(is_dim).await;
    edit(|status| status.proxy = Takeover::On);
    until(|| !is_dim()).await;
    edit(|status| status.proxy = Takeover::Off);
    until(is_dim).await;
}

#[tokio::test]
async fn a_paused_run_is_told_and_goes_on_from_the_menu() {
    let desk = desk(false).await;
    for (path, value) in [("enable", json!(true)), ("wifi", json!("pause"))] {
        desk.app.edit(&format!("/onDemand/{path}"), value).await;
    }
    let network = |network| desk.app.call("run.network", network);
    network(json!({"kind": "wifi"})).await.unwrap();
    desk.app.call("run.start", json!({})).await.unwrap();
    until(|| desk.item("Paused on Other Wi-Fi").is_some()).await;
    assert!(
        desk.item("Keep running").is_none(),
        "leaving it cannot be told"
    );
    network(json!({"kind": "wifi", "ssid": "home"}))
        .await
        .unwrap();
    until(|| desk.item("Paused on home").is_some()).await;
    let (_, mut requests) = desk.app.engine.open("ui.watch").unwrap();
    desk.choose("Paused on home").await;
    assert_eq!(asked(&mut requests).await, "show_window");
    desk.choose("Keep running").await;
    until(|| desk.item("Paused on home").is_none()).await;
    assert!(desk.item("Keep running").is_none() && desk.app.status().resumed);
}

#[tokio::test]
async fn nothing_brings_the_tray_back_once_the_app_exits() {
    let desk = desk(true).await;
    let last = desk.item("Direct").unwrap();
    desk.app.engine.leave(|| ());
    // macOS forgets the place of an item that is removed.
    let stays = cfg!(target_os = "macos");
    until(|| lock(&desk.system.tray).is_some() == stays).await;
    desk.system.click(last.id);
    sleep(Duration::from_millis(100)).await;
    assert_eq!(desk.app.setting("/patchClashConfig/mode"), "rule");
    desk.app
        .edit("/patchClashConfig/mode", json!("global"))
        .await;
    sleep(Duration::from_millis(100)).await;
    assert_eq!(lock(&desk.system.tray).is_some(), stays);
    assert!(!desk.item("Global").is_some_and(|item| item.checked));
}

#[cfg(target_os = "macos")]
#[tokio::test]
async fn a_node_picked_in_the_menu_is_the_one_used() {
    use crate::run::tests::core::Answer;

    let app = app_with(&rows(), true, || {}).await;
    app.edit("/currentProfileId", json!(1)).await;
    app.call("run.begin", json!({})).await.unwrap();
    app.seen_to("config.apply").await;
    app.applied().await;
    let group = json!({
        "name": "Proxy", "type": "Selector", "now": "One", "all": ["One", "Two"],
        "testUrl": "", "hidden": false, "icon": "", "emptyFallback": "",
    });
    let nodes = json!([{"name": "One", "type": "ss"}, {"name": "Two", "type": "ss"}]);
    let listed = json!({"order": ["Proxy"], "groups": [group], "nodes": nodes});
    let listed = json!({"sub": 900, "snapshot": listed});
    app.core.next("proxy.watch", Answer::Result(listed));
    let desk = Desk {
        app,
        system: Arc::default(),
    };
    desk.show().await;
    let (_, mut requests) = desk.app.engine.open("ui.watch").unwrap();
    until(|| desk.item("One").is_some_and(|item| item.checked)).await;
    desk.choose("Two").await;
    assert_eq!(asked(&mut requests).await, "picked");
    assert_eq!(desk.app.picks().await, json!({"Proxy": "Two"}));
    let seen = desk.seen_select().await;
    assert!(seen.contains(r#""proxy":"Two""#), "{seen}");
    until(|| desk.item("Two").is_some_and(|item| item.checked)).await;
}

#[cfg(target_os = "macos")]
#[tokio::test]
async fn a_group_is_tested_from_its_own_menu() {
    use crate::run::tests::core::Answer;

    let app = app_with(&rows(), true, || {}).await;
    app.edit("/currentProfileId", json!(1)).await;
    app.call("run.begin", json!({})).await.unwrap();
    app.seen_to("config.apply").await;
    app.applied().await;
    let group = |name: &str, node: &str| {
        json!({
            "name": name, "type": "Selector", "now": node, "all": [node],
            "testUrl": "", "hidden": false, "icon": "", "emptyFallback": "",
        })
    };
    let nodes = json!([{"name": "One", "type": "ss"}, {"name": "Two", "type": "ss"}]);
    let groups = [group("First", "One"), group("Second", "Two")];
    let listed = json!({"order": ["First", "Second"], "groups": groups, "nodes": nodes});
    app.core
        .next("proxy.groups", Answer::Result(listed.clone()));
    let listed = json!({"sub": 900, "snapshot": listed});
    app.core.next("proxy.watch", Answer::Result(listed));
    let desk = Desk {
        app,
        system: Arc::default(),
    };
    desk.show().await;
    let test = || {
        let menu = lock(&desk.system.tray).as_ref()?.menu.clone();
        find(&find(&menu, "Second")?.items, "Delay test")
    };
    until(|| test().is_some()).await;
    let shown = |node| desk.item(node).unwrap().extra.badge.unwrap().text;
    assert_eq!(shown("Two"), "");
    desk.app.core.next("delay.test", Answer::Withheld);
    desk.system.click(test().unwrap().id);
    until(|| shown("Two") == "…").await;
    assert_eq!(shown("One"), "");
    let seen = desk.app.seen_to("delay.test").await;
    let asked = super::control::call_in(&seen, "delay.test");
    assert!(asked.contains(r#""Two""#), "{asked}");
    let other = seen.iter().any(|call| call.contains(r#""proxy":"One""#));
    assert!(!other, "{seen:?}");
    let measured = Answer::Result(json!({"value": 45}));
    desk.app.core.release("delay.test", measured);
    until(|| shown("Two") != "…").await;
    assert_eq!(shown("Two"), "45 ms", "nothing else in between");
}

#[cfg(target_os = "macos")]
impl Desk {
    async fn seen_select(&self) -> String {
        let seen = self.app.seen_to("proxy.select").await;
        super::control::call_in(&seen, "proxy.select").to_owned()
    }
}

#[cfg(target_os = "macos")]
#[tokio::test]
async fn the_speeds_are_read_only_while_someone_can_see_them() {
    use crate::run::tests::core::Answer;

    let desk = desk(false).await;
    let (app, system) = (&desk.app, &desk.system);
    let speeds = |up: i64| {
        let traffic = json!({"up": up, "down": 2048, "totalUp": 0, "totalDown": 0});
        let opened = json!({"sub": 900 + up, "snapshot": traffic});
        app.core.next("traffic.watch", Answer::Result(opened));
    };
    let last = || lock(&system.titles).last().cloned().unwrap_or_default();
    app.edit("/appSettingProps/showTrayTitle", json!(false))
        .await;
    until(|| last() == "0 B/s\n0 B/s").await;
    assert_eq!(app.core.count("traffic.watch"), 0, "nothing runs");
    speeds(1);
    let observed = json!({"startedAt": 7});
    app.call("run.observed", observed).await.unwrap();
    until(|| last() == "1 B/s\n2 KB/s").await;
    system.light(false);
    until(|| app.core.count("$/cancel") > 0).await;
    speeds(3);
    sleep(Duration::from_millis(100)).await;
    assert_eq!(last(), "1 B/s\n2 KB/s");
    system.light(true);
    until(|| last() == "3 B/s\n2 KB/s").await;
}

#[cfg(target_os = "macos")]
#[tokio::test]
async fn the_clients_are_read_while_someone_can_see_them() {
    use crate::desktop::tray::TraySource;
    use crate::run::tests::core::Answer;

    let desk = desk(false).await;
    let core = &desk.app.core;
    let info = |id: u64, process: &str| {
        json!({
            "id": id, "start": id, "network": "tcp", "sourceIp": "127.0.0.1", "sourcePort": 1,
            "destinationPort": 443, "inboundType": "HTTP", "process": process, "upload": 0,
            "download": 0, "chains": [], "providerChains": [], "rule": "", "rulePayload": "",
        })
    };
    let listed = json!({"connections": [info(1, "a"), info(2, "b")]});
    core.next("connection.watch", Answer::Withheld);
    assert_eq!(core.count("connection.watch"), 0, "nothing runs");
    let shown = || {
        let clients = lock(&desk.system.clients).clone();
        let named = clients.into_iter().map(|client| match client.source {
            TraySource::Process(name) => format!("{name} {}", client.speed),
            source => panic!("{source:?}"),
        });
        named.collect::<Vec<_>>()
    };
    let observed = json!({"startedAt": 7});
    desk.app.call("run.observed", observed).await.unwrap();
    until(|| core.count("connection.watch") == 1).await;
    core.open("connection.watch", listed);
    until(|| shown() == ["b 0 B/s", "a 0 B/s"]).await;
    let moved = json!({"counters": [{"id": 1, "upload": 0, "download": 4096}]});
    core.event("connection.watch", moved);
    until(|| shown()[0].starts_with("a ") && shown()[0] != "a 0 B/s").await;
    desk.system.light(false);
    until(|| shown() == ["a 0 B/s", "b 0 B/s"]).await;
    assert_eq!(core.count("connection.watch"), 1);
    let observed = json!({"startedAt": null});
    desk.app.call("run.observed", observed).await.unwrap();
    until(|| shown().is_empty()).await;
}
