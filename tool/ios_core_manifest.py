#!/usr/bin/env python3
"""Writes the manifest that builds ios/Core against the concord submodule: ios_core_manifest.py <out dir>

Cargo reads profiles and patches from the root package only, so both are copied from concord's.

The crates come from <out dir>/concord: links to the submodule's files, but for the script engine's two, which hand
its runs to ios/Core/web_script.rs, and MITM's choice of connections, which reads the host from the TLS hello.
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
