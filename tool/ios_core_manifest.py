#!/usr/bin/env python3
"""Writes the manifest that builds ios/Core against the concord submodule: ios_core_manifest.py <out dir>

Cargo reads profiles and patches from the root package only, so both are copied from concord's.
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
    spec = re.sub(r'path = "([^"]+)"', lambda m: f'path = "{rel}/{m[1]}"', spec)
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
        f'[workspace]\n\n{body}\n\n{kept}'
    )
shutil.copy(os.path.join(concord, 'Cargo.lock'), os.path.join(out, 'Cargo.lock'))
