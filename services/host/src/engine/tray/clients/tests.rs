use serde_json::{json, Value as Json};

use super::*;

const NONE: Helped = &|_, _| None;

fn info(id: u64, process: &str, moved: u64) -> Json {
    json!({
        "id": id, "start": id, "network": "tcp", "sourceIp": "127.0.0.1", "sourcePort": 1,
        "destinationPort": 443, "inboundType": "HTTP", "process": process,
        "upload": 0, "download": moved, "chains": [], "providerChains": [], "rule": "",
        "rulePayload": "",
    })
}

fn of(info: Json) -> ConnectionInfo {
    serde_json::from_value(info).unwrap()
}

fn listed(table: &Table) -> Vec<(String, String)> {
    let named = |client: TrayClient| match client.source {
        TraySource::Process(name) | TraySource::Device(name) => (name, client.speed),
        TraySource::App(path) => (path.display().to_string(), client.speed),
    };
    table.fastest().into_iter().map(named).collect()
}

fn delta(delta: Json) -> Vec<ConnectionDelta> {
    vec![serde_json::from_value(delta).unwrap()]
}

fn take(table: &mut Table, batch: Vec<ConnectionDelta>) -> bool {
    table.take(batch, NONE)
}

fn rows(rows: &[(&str, &str)]) -> Vec<(String, String)> {
    let owned = |(name, speed): &(&str, &str)| (name.to_string(), speed.to_string());
    rows.iter().map(owned).collect()
}

#[test]
fn the_fastest_client_goes_first_each_second() {
    let connections = vec![of(info(1, "a", 9000)), of(info(2, "b", 0))];
    let mut table = Table::of(
        ConnectionSnapshot {
            connections,
            more: None,
        },
        NONE,
    );
    assert_eq!(listed(&table), rows(&[("b", "0 B/s"), ("a", "0 B/s")]));
    let count = |id: u64, total: u64| json!({"id": id, "upload": total, "download": 0});
    assert!(take(
        &mut table,
        delta(json!({"counters": [count(1, 9500), count(2, 100)]}))
    ));
    table.settle(SECOND);
    assert_eq!(listed(&table), rows(&[("a", "500 B/s"), ("b", "100 B/s")]));
    take(
        &mut table,
        delta(json!({"counters": [count(1, 9500), count(2, 2148)]})),
    );
    table.settle(2 * SECOND);
    assert_eq!(listed(&table), rows(&[("b", "1 KB/s"), ("a", "0 B/s")]));
    table.settle(SECOND);
    assert_eq!(listed(&table), rows(&[("b", "0 B/s"), ("a", "0 B/s")]));
}

#[test]
fn a_connection_that_came_and_went_counts_and_its_client_stays() {
    let mut table = Table::default();
    let gone = json!({
        "opened": [info(1, "a", 10)], "closed": [1],
        "counters": [{"id": 1, "upload": 20, "download": 30}],
    });
    assert!(!take(&mut table, delta(gone)), "no report of a second");
    table.settle(Duration::from_millis(100));
    assert_eq!(listed(&table), rows(&[("a", "50 B/s")]));
    assert!(table.open.is_empty() && !table.is_quiet());
    table.settle(SECOND);
    assert_eq!(listed(&table), rows(&[("a", "0 B/s")]));
    table.settle(GONE_AFTER);
    assert!(listed(&table).is_empty() && table.places.is_empty() && table.is_quiet());
}

#[test]
fn helpers_count_as_their_app_and_strangers_by_address() {
    let source = |change: Json| {
        let mut info = info(1, "", 0);
        info.as_object_mut()
            .unwrap()
            .extend(change.as_object().unwrap().clone());
        super::source(&of(info), &|service, port| {
            assert!(service.ends_with("N"));
            (port == 1).then(|| "/System/Applications/Mail.app/Contents/MacOS/Mail".into())
        })
    };
    let helper = "/Applications/A.app/Contents/Frameworks/B.app/Contents/MacOS/B";
    let app = |path: &str| Some(TraySource::App(path.into()));
    assert_eq!(
        source(json!({"processPath": helper})),
        app("/Applications/A.app")
    );
    assert_eq!(
        source(json!({"processPath": "/usr/bin/curl"})),
        app("/usr/bin/curl")
    );
    let service = "/System/Library/Frameworks/W.framework/XPCServices/N.xpc/Contents/MacOS/N";
    assert_eq!(
        source(json!({"processPath": service})),
        app("/System/Applications/Mail.app")
    );
    assert_eq!(
        source(json!({"processPath": service, "sourcePort": 2})),
        app(service)
    );
    let device = Some(TraySource::Device("192.168.1.9".into()));
    assert_eq!(source(json!({"sourceIp": "::ffff:192.168.1.9"})), device);
    assert_eq!(source(json!({})), None);
    assert_eq!(
        source(json!({"sourceIp": "198.18.0.1", "inboundType": "Tun"})),
        None
    );
}
