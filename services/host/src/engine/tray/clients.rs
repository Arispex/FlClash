//! Who moves the most traffic right now, for the macOS menu.

use std::collections::hash_map::{Entry, HashMap};
use std::future::pending;
use std::net::IpAddr;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use concord_proto::types::{ConnectionDelta, ConnectionInfo, ConnectionSnapshot};
use tokio::sync::watch::Receiver;
use tokio::time::{timeout_at, Instant};

use super::speed::size;
use crate::desktop::tray::{TrayClient, TraySource};
use crate::desktop::Platform;
use crate::engine::control::Engine;
use crate::engine::feed::REOPEN_AFTER;
use crate::relay::Caller;

pub(super) const ROWS: usize = 5;
const SECOND: Duration = Duration::from_secs(1);
/// The Core reports the traffic each second, and nothing at all once none moves.
const QUIET_AFTER: Duration = Duration::from_millis(1500);
const GONE_AFTER: Duration = Duration::from_secs(60);
/// What the bundle of a service that works for an app ends in.
const SERVICE: &str = "xpc";
const WATCH: &str = r#"{"maxBatchMs":250}"#;

/// Reads none while nobody sees the screens.
pub(super) async fn follow<P: Platform>(
    engine: Arc<Engine>,
    platform: Arc<P>,
    mut seen: Receiver<bool>,
) {
    let mut look = engine.core.run().shown().look();
    let mut sessions = engine.sources.relay.sessions();
    let (looked, session) = (look.clone(), sessions.clone());
    let wanted = || (looked.borrow().started_at, *session.borrow());
    let mut held = None;
    let mut shown = vec![];
    loop {
        let run = wanted();
        let is_seen = *seen.borrow_and_update();
        if held.replace(run).is_some_and(|held| held != run) {
            shown.clear();
            platform.set_tray_clients(vec![]).await;
        }
        let reads = is_seen && run.0.is_some();
        let core = engine.sources.relay.caller().filter(|_| reads);
        let reading = async {
            if let Some(core) = core {
                read(core, &engine, &*platform, &mut shown).await;
            }
            pending::<()>().await
        };
        let changed = async {
            loop {
                let changed = tokio::select! {
                    changed = seen.changed() => changed,
                    changed = look.changed() => changed,
                    changed = sessions.changed() => changed,
                };
                let is_same = *seen.borrow() == is_seen && wanted() == run;
                if changed.is_err() || !is_same {
                    return changed;
                }
            }
        };
        let changed = tokio::select! {
            changed = changed => changed,
            () = reading => return,
        };
        if changed.is_err() {
            return;
        }
        if reads {
            for client in &mut shown {
                client.speed = text(0);
            }
            platform.set_tray_clients(shown.clone()).await;
        }
    }
}

async fn read(
    core: Caller,
    engine: &Engine,
    platform: &impl Platform,
    shown: &mut Vec<TrayClient>,
) {
    loop {
        match core.call("connection.watch", WATCH).opened().await {
            Ok((now, mut later)) => {
                let now = now.unwrap_or(ConnectionSnapshot {
                    connections: vec![],
                    more: None,
                });
                let helped = |service: &Path, port| platform.helped_app(service, port);
                let mut table = Table::of(now, &helped);
                let mut settled = Instant::now();
                loop {
                    let fastest = table.fastest();
                    if *shown != fastest {
                        shown.clone_from(&fastest);
                        platform.set_tray_clients(fastest).await;
                    }
                    let next = if table.is_quiet() {
                        let next = later.next().await;
                        settled = Instant::now();
                        Ok(next)
                    } else {
                        timeout_at(settled + QUIET_AFTER, later.next()).await
                    };
                    let is_report = match next {
                        Ok(Some(batch)) => table.take(batch, &helped),
                        Ok(None) => break,
                        Err(_) => true,
                    };
                    if is_report {
                        table.settle(settled.elapsed());
                        settled = Instant::now();
                    }
                }
            }
            Err(error) => engine.log(&format!("connection.watch: {error}")),
        }
        if !core.may_reopen(REOPEN_AFTER).await {
            return;
        }
    }
}

type Helped<'a> = &'a (dyn Fn(&Path, u16) -> Option<PathBuf> + Sync);

struct Client {
    source: TraySource,
    moved: u64,
    speed: u64,
    open: usize,
    /// How long it has had no connection.
    gone_for: Duration,
}

struct Open {
    client: usize,
    total: u64,
}

/// Keeps a client for a while after its last connection, so an open menu does not jump.
#[derive(Default)]
struct Table {
    clients: HashMap<usize, Client>,
    places: HashMap<TraySource, usize>,
    open: HashMap<u64, Open>,
    /// Of `clients`, the fastest first and otherwise as they were.
    order: Vec<usize>,
    last: usize,
}

impl Table {
    fn of(now: ConnectionSnapshot, helped: Helped) -> Self {
        let mut connections = now.connections;
        connections.sort_by_key(|info| std::cmp::Reverse(info.start));
        let mut table = Table::default();
        for info in &connections {
            table.opened(info, info.upload + info.download, helped);
        }
        table
    }

    fn opened(&mut self, info: &ConnectionInfo, total: u64, helped: Helped) {
        let Some(source) = source(info, helped) else {
            return;
        };
        let client = *self.places.entry(source).or_insert_with_key(|source| {
            self.last += 1;
            self.order.push(self.last);
            let client = Client {
                source: source.clone(),
                moved: 0,
                speed: 0,
                open: 0,
                gone_for: Duration::ZERO,
            };
            self.clients.insert(self.last, client);
            self.last
        });
        if let Entry::Vacant(place) = self.open.entry(info.id) {
            place.insert(Open { client, total });
            if let Some(client) = self.clients.get_mut(&client) {
                client.open += 1;
                client.gone_for = Duration::ZERO;
            }
        }
    }

    /// Whether the Core's report of the last second was among them.
    fn take(&mut self, batch: Vec<ConnectionDelta>, helped: Helped) -> bool {
        let mut is_report = false;
        for delta in batch {
            for info in &delta.opened {
                self.opened(info, 0, helped);
                self.moved_to(info.id, info.upload + info.download);
            }
            for counter in &delta.counters {
                self.moved_to(counter.id, counter.upload + counter.download);
            }
            is_report |= delta.counters.len() > delta.closed.len();
            for id in &delta.closed {
                let closed = self.open.remove(id);
                let client = closed.and_then(|open| self.clients.get_mut(&open.client));
                if let Some(client) = client {
                    client.open -= 1;
                }
            }
        }
        is_report
    }

    fn moved_to(&mut self, id: u64, total: u64) {
        if let Some(open) = self.open.get_mut(&id) {
            if let Some(client) = self.clients.get_mut(&open.client) {
                client.moved += total.saturating_sub(open.total);
            }
            open.total = open.total.max(total);
        }
    }

    fn settle(&mut self, after: Duration) {
        let seconds = after.max(SECOND).as_secs_f64();
        for client in self.clients.values_mut() {
            client.speed = (std::mem::take(&mut client.moved) as f64 / seconds) as u64;
            if client.open == 0 {
                client.gone_for += after;
            }
        }
        self.clients
            .retain(|_, client| client.gone_for < GONE_AFTER || client.speed > 0);
        let clients = &self.clients;
        self.places.retain(|_, client| clients.contains_key(client));
        self.order.retain(|client| clients.contains_key(client));
        self.order
            .sort_by_key(|client| std::cmp::Reverse(clients[client].speed));
    }

    /// Whether nothing changes until the Core tells of more.
    fn is_quiet(&self) -> bool {
        let mut clients = self.clients.values();
        clients.all(|client| client.moved == 0 && client.speed == 0 && client.open > 0)
    }

    fn fastest(&self) -> Vec<TrayClient> {
        let order = self.order.iter().take(ROWS);
        order
            .map(|client| {
                let client = &self.clients[client];
                TrayClient {
                    source: client.source.clone(),
                    speed: text(client.speed),
                }
            })
            .collect()
    }
}

/// None for a local one whose process the Core did not find.
fn source(info: &ConnectionInfo, helped: Helped) -> Option<TraySource> {
    let given = |text: &Option<String>| text.clone().filter(|text| !text.is_empty());
    if let Some(path) = given(&info.process_path) {
        let path = Path::new(&path);
        let mut around = path.ancestors().filter_map(Path::extension);
        let helped = around
            .any(|extension| extension == SERVICE)
            .then(|| helped(path, info.source_port))
            .flatten();
        return Some(TraySource::App(app_of(helped.as_deref().unwrap_or(path))));
    }
    if let Some(name) = given(&info.process) {
        return Some(TraySource::Process(name));
    }
    if ["Tun", "Inner"].contains(&info.inbound_type.as_str()) {
        return None;
    }
    let address = info.source_ip.parse::<IpAddr>().ok()?.to_canonical();
    (!address.is_loopback()).then(|| TraySource::Device(address.to_string()))
}

/// The outermost bundle around it, so an app's helpers count as the app.
fn app_of(process: &Path) -> PathBuf {
    let bundles = process.ancestors();
    let outermost = bundles
        .filter(|path| path.extension().is_some_and(|extension| extension == "app"))
        .last();
    outermost.unwrap_or(process).into()
}

fn text(speed: u64) -> String {
    format!("{}/s", size(speed as i64))
}

#[cfg(test)]
mod tests;
