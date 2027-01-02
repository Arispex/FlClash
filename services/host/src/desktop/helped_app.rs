//! Which app a process of the system's works for, such as Safari's network process.

use std::collections::BTreeMap;
use std::ffi::{c_int, c_void, OsStr};
use std::mem::{size_of, transmute, zeroed};
use std::os::unix::ffi::OsStrExt;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::{Duration, Instant};

use concord_common::sync::lock;

const PATH_MAX: usize = 4096;
/// Of `socket_fdinfo`, which libc lacks.
const SOCKET_INFO: c_int = 3;
const SOCKET_FDINFO: usize = 792;
const KIND: usize = 256;
const LOCAL_PORT: usize = 268;
const INTERNET_KINDS: [u32; 2] = [1, 2];

type Responsible = unsafe extern "C" fn(libc::pid_t) -> libc::pid_t;

struct Helpers {
    listed_at: Instant,
    all: Vec<(libc::pid_t, PathBuf)>,
}

/// A page opens many connections at once, and going through every process takes milliseconds.
static KNOWN: Mutex<BTreeMap<PathBuf, Helpers>> = Mutex::new(BTreeMap::new());
const LIST_AGAIN_AFTER: Duration = Duration::from_secs(1);

/// The program `service` works for. Of several processes of it, `port` tells the one.
pub fn of(service: &Path, port: u16) -> Option<PathBuf> {
    let mut known = lock(&KNOWN);
    let held = known.get(service);
    if let Some(app) = held.and_then(|held| held.with_port(service, port)) {
        return Some(app);
    }
    if held.is_none_or(|held| held.listed_at.elapsed() > LIST_AGAIN_AFTER) {
        let helpers = Helpers::list(service)?;
        let found = helpers.with_port(service, port);
        known.insert(service.into(), helpers);
        if found.is_some() {
            return found;
        }
    }
    known.get(service)?.only_one()
}

impl Helpers {
    fn list(service: &Path) -> Option<Self> {
        let responsible = responsible()?;
        let pids = pids().into_iter();
        let all = pids.filter(|pid| program(*pid).as_deref() == Some(service));
        let all = all.filter_map(|pid| Some((pid, program(unsafe { responsible(pid) })?)));
        Some(Self {
            all: all.collect(),
            listed_at: Instant::now(),
        })
    }

    fn with_port(&self, service: &Path, port: u16) -> Option<PathBuf> {
        let mut all = self.all.iter();
        let is_it =
            |pid: libc::pid_t| has_port(pid, port) && program(pid).as_deref() == Some(service);
        all.find_map(|(pid, app)| is_it(*pid).then(|| app.clone()))
    }

    fn only_one(&self) -> Option<PathBuf> {
        let (_, first) = self.all.first()?;
        let is_only = self.all.iter().all(|(_, app)| app == first);
        is_only.then(|| first.clone())
    }
}

/// What Activity Monitor and the privacy prompts go by; no header declares it.
fn responsible() -> Option<Responsible> {
    let name = c"responsibility_get_pid_responsible_for_pid";
    unsafe {
        let found = libc::dlsym(libc::RTLD_DEFAULT, name.as_ptr());
        (!found.is_null()).then(|| transmute::<*mut c_void, Responsible>(found))
    }
}

fn pids() -> Vec<libc::pid_t> {
    unsafe {
        let count = libc::proc_listallpids(std::ptr::null_mut(), 0).max(0) as usize + 64;
        let mut pids = vec![0; count];
        let bytes = (count * size_of::<libc::pid_t>()) as c_int;
        let listed = libc::proc_listallpids(pids.as_mut_ptr().cast(), bytes);
        pids.truncate(listed.max(0) as usize);
        pids
    }
}

fn program(pid: libc::pid_t) -> Option<PathBuf> {
    let mut path = [0u8; PATH_MAX];
    let length = unsafe { libc::proc_pidpath(pid, path.as_mut_ptr().cast(), PATH_MAX as u32) };
    let length = usize::try_from(length).ok().filter(|length| *length > 0)?;
    Some(OsStr::from_bytes(&path[..length]).into())
}

fn has_port(pid: libc::pid_t, port: u16) -> bool {
    let list = libc::PROC_PIDLISTFDS;
    unsafe {
        let bytes = libc::proc_pidinfo(pid, list, 0, std::ptr::null_mut(), 0).max(0);
        let mut files =
            vec![zeroed::<libc::proc_fdinfo>(); bytes as usize / size_of::<libc::proc_fdinfo>()];
        let read = libc::proc_pidinfo(pid, list, 0, files.as_mut_ptr().cast(), bytes).max(0);
        files.truncate(read as usize / size_of::<libc::proc_fdinfo>());
        files.iter().any(|file| {
            let mut info = [0u8; SOCKET_FDINFO];
            let (at, size) = (info.as_mut_ptr().cast(), SOCKET_FDINFO as c_int);
            file.proc_fdtype == libc::PROX_FDTYPE_SOCKET as u32
                && libc::proc_pidfdinfo(pid, file.proc_fd, SOCKET_INFO, at, size) == size
                && local_port(&info) == Some(port)
        })
    }
}

fn local_port(info: &[u8; SOCKET_FDINFO]) -> Option<u16> {
    let kind = u32::from_ne_bytes(info[KIND..KIND + 4].try_into().ok()?);
    let port = u16::from_be_bytes([info[LOCAL_PORT], info[LOCAL_PORT + 1]]);
    INTERNET_KINDS.contains(&kind).then_some(port)
}

#[cfg(test)]
mod tests {
    use std::net::{TcpListener, UdpSocket};

    use super::*;

    #[test]
    fn a_process_has_the_ports_of_its_sockets() {
        let own = std::process::id() as libc::pid_t;
        let tcp = TcpListener::bind("127.0.0.1:0").unwrap();
        let udp = UdpSocket::bind("[::1]:0").unwrap();
        let ports = [tcp.local_addr().unwrap(), udp.local_addr().unwrap()].map(|at| at.port());
        assert!(ports.iter().all(|port| has_port(own, *port)));
        drop(tcp);
        assert!(!has_port(own, ports[0]));
    }

    #[test]
    fn a_running_program_works_for_one_and_an_unknown_one_for_none() {
        let own = std::env::current_exe().unwrap().canonicalize().unwrap();
        assert!(of(&own, 0).is_some_and(|app| app.is_absolute()));
        assert_eq!(of(Path::new("/nowhere"), 0), None);
    }
}
