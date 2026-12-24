#!/usr/bin/env python3
"""Writes the manifest that builds ios/Core against the concord submodule: ios_core_manifest.py <out dir>

Cargo reads profiles and patches from the root package only, so both are copied from concord's.

The crates come from <out dir>/concord: links to the submodule's files, but for the script engine's two, which hand
its runs to ios/Core/web_script.rs, MITM's choice of connections, which reads the host from the TLS hello, what tells
a Stash override from a Surge module, and the module rules PROTOCOL,TLS and PROTOCOL,HTTP, which read what MITM found a
connection to speak.
"""
import os
import re
import shutil
import sys

root = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
concord = os.path.join(root, 'concord')
out = os.path.abspath(sys.argv[1])
os.makedirs(out, exist_ok=True)
rel = os.path.relpath(concord, out)
tree = os.path.join(out, 'concord')
engine = 'crates/mitm/src/quickjs'
web = os.path.relpath(os.path.join(root, 'ios/Core/web_script.rs'), os.path.join(tree, engine))
thread = '    std::thread::Builder::new()\n        .name("mitm-script"'
changes = {
    f'{engine}/run.rs': [
        ('enum Msg {', f'#[path = "{web}"]\npub(super) mod web;\n\nenum Msg {{'),
        (
            thread,
            '    let setup = if web::active() {\n'
            '        match web::execute(setup, &invocation, trust.clone(), pool).await {\n'
            '            Ok(result) => return result,\n'
            '            Err(setup) => setup,\n'
            '        }\n    } else {\n        setup\n    };\n'
            + thread,
        ),
    ],
    f'{engine}/mod.rs': [
        ('                bytecode,\n', '                bytecode: run::web::kept(text, bytecode),\n'),
    ],
    # Hosts that share an address all go by the name last resolved to it, listed or not.
    'crates/mitm/src/engine.rs': [
        (
            '        if !domain.is_empty() {\n            return if flow.name.is_sniffed() {',
            '        if port == HTTPS_PORT\n'
            '            && flow.dst_ip.is_some()\n'
            '            && !flow.name.is_sniffed()\n'
            '            && hosts.includes_any()\n'
            '        {\n            return true;\n        }\n'
            '        if !domain.is_empty() {\n            return if flow.name.is_sniffed() {',
        ),
        # A record of TLS that holds no ClientHello is another protocol in its clothes.
        (
            'protocols, deadline).await else {\n            return declined(peeker);',
            'protocols, deadline).await else {\n            return declined_as(peeker, AppProtocol::Other);',
        ),
        (
            'fn declined(peeker: Peeker) -> Offer {\n'
            '    let (stream, head) = peeker.into_parts();\n'
            '    Offer::Declined { stream, head }\n}',
            'fn declined(peeker: Peeker) -> Offer {\n'
            '    let protocol = if peeker.buf.first() == Some(&RECORD_TYPE_HANDSHAKE) {\n'
            '        AppProtocol::Tls\n'
            '    } else if looks_like_http(&peeker.buf) {\n'
            '        AppProtocol::Http\n'
            '    } else {\n        AppProtocol::Other\n    };\n'
            '    declined_as(peeker, protocol)\n}\n\n'
            'fn declined_as(peeker: Peeker, protocol: AppProtocol) -> Offer {\n'
            '    let (stream, head) = peeker.into_parts();\n'
            '    Offer::Declined { stream, head, protocol: Some(protocol) }\n}',
        ),
        ('return Offer::Declined { stream, head };', 'return Offer::Declined { stream, head, protocol: None };'),
        (
            'use concord_common::mesh::Refused;',
            'use concord_common::mesh::Refused;\nuse concord_common::meta::AppProtocol;',
        ),
    ],
    'crates/mitm/src/facade.rs': [
        (
            '                head: head.into(),\n',
            '                head: head.into(),\n                protocol: None,\n',
        ),
    ],
    'crates/common/src/intercept.rs': [
        (
            '        head: bytes::Bytes,\n',
            '        head: bytes::Bytes,\n        protocol: Option<crate::meta::AppProtocol>,\n',
        ),
    ],
    'crates/common/src/meta.rs': [
        (
            '/// Filled in as routing progresses',
            '#[derive(Clone, Copy, Debug, PartialEq, Eq)]\n'
            'pub enum AppProtocol {\n    Tls,\n    Http,\n    Other,\n}\n\n'
            '/// Filled in as routing progresses',
        ),
        (
            '    pub http: Option<Arc<HttpFacts>>,\n',
            '    pub http: Option<Arc<HttpFacts>>,\n    pub protocol: Option<AppProtocol>,\n',
        ),
    ],
    # A line of a script in a Stash override may look like a section, but is indented.
    'crates/config/src/mitm/module/stash/mod.rs': [
        (
            ".any(|line| line.starts_with('[') && line.ends_with(']'));",
            ".any(|line| line.starts_with('[') && line.ends_with(']'))\n"
            "        && text.lines().any(|line| line.starts_with('['));",
        ),
    ],
    'crates/config/src/mitm/module/rule.rs': [
        (
            '                "UDP" => "UDP",\n',
            '                "UDP" => "UDP",\n'
            '                "TLS" => "TLS",\n'
            '                "HTTP" => "HTTP",\n',
        ),
    ],
    'crates/config/src/rule.rs': [
        (
            'pub enum NetworkKind {\n    Tcp,\n    Udp,\n',
            'pub enum NetworkKind {\n    Tcp,\n    Udp,\n    Tls,\n    Http,\n',
        ),
        (
            '            "UDP" => Cond::Network(NetworkKind::Udp),\n',
            '            "UDP" => Cond::Network(NetworkKind::Udp),\n'
            '            "TLS" => Cond::Network(NetworkKind::Tls),\n'
            '            "HTTP" => Cond::Network(NetworkKind::Http),\n',
        ),
    ],
    'crates/rules/src/payload.rs': [
        (
            '        Cond::Network(NetworkKind::Udp) => "udp".to_string(),\n',
            '        Cond::Network(NetworkKind::Udp) => "udp".to_string(),\n'
            '        Cond::Network(NetworkKind::Tls) => "tls".to_string(),\n'
            '        Cond::Network(NetworkKind::Http) => "http".to_string(),\n',
        ),
    ],
    'crates/rules/src/compile.rs': [
        (
            '        Cond::Network(NetworkKind::Udp) => Node::Network(Network::Udp),\n',
            '        Cond::Network(NetworkKind::Udp) => Node::Network(Network::Udp),\n'
            '        Cond::Network(NetworkKind::Tls) => Node::Protocol(AppProtocol::Tls),\n'
            '        Cond::Network(NetworkKind::Http) => Node::Protocol(AppProtocol::Http),\n',
        ),
        (
            'use concord_common::{InboundKind, Network};',
            'use concord_common::meta::AppProtocol;\nuse concord_common::{InboundKind, Network};',
        ),
    ],
    # A connection MITM did not look at is undecided, so that NOT does not take it for another protocol.
    'crates/rules/src/eval.rs': [
        ('    Network(Network),\n', '    Network(Network),\n    Protocol(AppProtocol),\n'),
        (
            '            Node::Network(network) => self.flow.network == *network,\n',
            '            Node::Network(network) => self.flow.network == *network,\n'
            '            Node::Protocol(protocol) => {\n'
            '                let request = self.state.http.as_ref().map(|http| {\n'
            '                    if http.url.starts_with("https:") {\n'
            '                        AppProtocol::Tls\n'
            '                    } else {\n                        AppProtocol::Http\n                    }\n'
            '                });\n'
            '                let spoken = request.or(self.state.protocol);\n'
            '                self.unknown = spoken.is_none();\n'
            '                spoken == Some(*protocol)\n            }\n',
        ),
        (
            'use concord_common::{FlowMeta, InboundKind, Network, RouteState};',
            'use concord_common::meta::AppProtocol;\n'
            'use concord_common::{FlowMeta, InboundKind, Network, RouteState};',
        ),
    ],
    'crates/tunnel/src/flow.rs': [
        (
            '    pub http: Option<Arc<HttpFacts>>,\n',
            '    pub http: Option<Arc<HttpFacts>>,\n    pub protocol: Option<concord_common::meta::AppProtocol>,\n',
        ),
        ('            http: None,\n', '            http: None,\n            protocol: None,\n'),
        (
            '            http: self.http.clone(),\n',
            '            http: self.http.clone(),\n            protocol: self.protocol,\n',
        ),
    ],
    'crates/tunnel/src/tcp.rs': [
        (
            '            Offer::Declined { stream, head } => (stream, head),\n',
            '            Offer::Declined { stream, head, protocol } => {\n'
            '                flow.protocol = protocol;\n                (stream, head)\n            }\n',
        ),
    ],
}


def write(path, text):
    """Leaves a file that says so already alone: Cargo rebuilds by the time a file was written."""
    if os.path.islink(path):
        os.unlink(path)
    if not os.path.exists(path) or open(path).read() != text:
        with open(path, 'w') as file:
            file.write(text)


def mirror(path=''):
    here, there = os.path.join(concord, path), os.path.join(tree, path)
    if os.path.islink(there):
        os.unlink(there)
    os.makedirs(there, exist_ok=True)
    names = set(os.listdir(here)) - {'.git', 'target'}
    for name in set(os.listdir(there)) - names:
        os.unlink(os.path.join(there, name))
    for name in names:
        inner = os.path.join(path, name)
        link = os.path.join(there, name)
        if inner in changes:
            with open(os.path.join(here, name)) as file:
                text = file.read()
            for old, new in changes[inner]:
                if text.count(old) != 1:
                    sys.exit(f'{inner} no longer has the one place this build changes: {old!r}')
                text = text.replace(old, new)
            write(link, text)
        elif any(changed.startswith(f'{inner}/') for changed in changes):
            mirror(inner)
        elif not os.path.islink(link):
            os.symlink(os.path.relpath(os.path.join(here, name), there), link)


mirror()

with open(os.path.join(concord, 'Cargo.toml')) as file:
    workspace = file.read()
with open(os.path.join(concord, 'bins/ios/Cargo.toml')) as file:
    ios = file.read()

tables = re.split(r'(?m)^(?=\[)', workspace)
kept = ''.join(t for t in tables if re.match(r'\[(profile|patch)\b', t))
kept = re.sub(r'path = "(vendor/[^"]+)"', lambda m: f'path = "{rel}/{m[1]}"', kept)
shared = dict(re.findall(r'(?m)^([\w-]+) = (.+)$', next(t for t in tables if t.startswith('[workspace.dependencies]'))))


def dependency(line):
    match = re.match(r'([\w-]+) = \{ workspace = true(?:, features = \[(.*?)\])? \}', line)
    if not match:
        return line
    name, extra = match.groups()
    extra = f'"script"{", " + extra if extra else ""}' if name == 'concord-engine' else extra
    spec = shared[name]
    if spec.startswith('"'):
        spec = f'{{ version = {spec} }}'
    spec = re.sub(r'path = "([^"]+)"', lambda m: f'path = "concord/{m[1]}"', spec)
    if extra:
        found = re.search(r'features = \[(.*?)\]', spec)
        if found:
            spec = spec.replace(found[0], f'features = [{found[1]}, {extra}]')
        else:
            spec = spec[:-1].rstrip() + f', features = [{extra}] }}'
    return f'{name} = {spec}'


wanted = [t for t in re.split(r'(?m)^(?=\[)', ios) if re.match(r'\[(dependencies|target)', t)]
body = '\n'.join(dependency(line) for t in wanted for line in t.splitlines())
# rquickjs ships no bindings for iOS; concord asks for generated ones on Android the same way.
body += '\n\n[target.\'cfg(target_os = "ios")\'.dependencies.rquickjs]\n' + (
    f'version = {re.search(r"version = (\S+?),", shared["rquickjs"])[1]}\ndefault-features = false\nfeatures = ["bindgen"]'
)
source = os.path.relpath(os.path.join(root, 'ios/Core/lib.rs'), out)
with open(os.path.join(out, 'Cargo.toml'), 'w') as file:
    file.write(
        '[package]\nname = "concord-ios-app"\nversion = "0.1.0"\nedition = "2024"\npublish = false\n\n'
        f'[lib]\nname = "concord_ios"\npath = "{source}"\ncrate-type = ["staticlib"]\n\n'
        f'[workspace]\nexclude = ["concord"]\n\n{body}\n\n{kept}'
    )
shutil.copy(os.path.join(concord, 'Cargo.lock'), os.path.join(out, 'Cargo.lock'))
