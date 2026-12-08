#!/usr/bin/env python3
"""Staged native acceptance. No user projects or desktop-lab dependencies are used."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
import time

ROOT = Path(__file__).resolve().parents[1]
CRATES = ('flush-types', 'flush-math', 'flush-assets', 'flush-geometry',
          'flush-animation', 'flush-document', 'flush-commands', 'flush-engine',
          'flush-render', 'flush-io', 'flush-export')


def prepare_workspace(root, destination):
    """Copy the engine only; preserve the canonical workspace and source tree."""
    destination.mkdir()
    for name in CRATES:
        shutil.copytree(root / 'engine/crates' / name,
                        destination / 'engine/crates' / name,
                        ignore=shutil.ignore_patterns('target', '.git'))
    shutil.copy2(root / 'rust-toolchain.toml', destination)
    # Embedded native fixtures, copied explicitly into the isolated workspace.
    for fixture in map(Path, ('fixtures/lab/escena-base.json', 'fixtures/svg/v04-subset.svg')):
        (destination / fixture).parent.mkdir(parents=True, exist_ok=True)
        shutil.copy2(root / fixture, destination / fixture)
    members = [f'engine/crates/{name}' for name in CRATES]
    (destination / 'Cargo.toml').write_text(
        '[workspace]\nresolver = "2"\nmembers = ' + json.dumps(members) + '\n', encoding='utf-8')
    digest = hashlib.sha256()
    for p in sorted(destination.rglob('*')):
        if p.is_file():
            digest.update(p.relative_to(destination).as_posix().encode() + b'\0')
            digest.update(hashlib.sha256(p.read_bytes()).digest())
    return digest.hexdigest()


class Validation:
    def __init__(self, folder, version, mode):
        self.folder = folder
        self.report = {'version': version, 'mode': mode, 'platform': sys.platform,
                       'started_utc': time.strftime('%Y-%m-%dT%H:%M:%SZ', time.gmtime()),
                       'stages': [], 'manual_gates': {'A00': 'pending approval',
                       'A01': 'pending hardware benchmarks and backend approval',
                       'V01': 'pending interactive acceptance',
                       'V02': 'pending interactive acceptance',
                       'V03': 'pending interactive acceptance',
                       'V04': 'pending interactive acceptance and remaining integrations'}}
        self.write()

    def write(self):
        tmp = self.folder / 'report.tmp'
        tmp.write_text(json.dumps(self.report, ensure_ascii=False, indent=2) + '\n', encoding='utf-8')
        tmp.replace(self.folder / 'report.json')

    def stage(self, name, commands, *, enabled=True, requires=(), timeout=900):
        states = {s['name']: s['status'] for s in self.report['stages']}
        entry = {'name': name, 'status': 'pending', 'commands': [], 'log': name + '.log'}
        self.report['stages'].append(entry)
        log = self.folder / entry['log']
        missing = [r for r in requires if states.get(r) != 'passed']
        if not enabled or missing:
            entry.update(status='skipped', reason='disabled by mode' if not enabled else 'prerequisite not passed: '+', '.join(missing))
            log.write_text(entry['reason']+'\n', encoding='utf-8')
        else:
            entry['status'] = 'running'; self.write()
            start = time.monotonic()
            with log.open('w', encoding='utf-8', errors='replace') as out:
                try:
                    for argv, cwd in commands:
                        argv = list(map(str, argv))
                        item = {'argv': argv, 'cwd': str(cwd)}
                        entry['commands'].append(item); self.write()
                        out.write('$ ' + subprocess.list2cmdline(argv) + '\n'); out.flush()
                        # No shell and no implicit installation. Cargo may resolve packages unless --offline.
                        result = subprocess.run(argv, cwd=cwd, stdout=out, stderr=subprocess.STDOUT, timeout=timeout)
                        item['exit_code'] = result.returncode
                        if result.returncode:
                            entry.update(status='failed', reason=f'exit {result.returncode}'); break
                    else:
                        entry['status'] = 'passed'
                except FileNotFoundError as exc:
                    entry.update(status='blocked', reason=str(exc))
                    out.write(str(exc)+'\n')
                except subprocess.TimeoutExpired:
                    entry.update(status='failed', reason=f'command timeout ({timeout}s)'); out.write(entry['reason']+'\n')
                except KeyboardInterrupt:
                    entry.update(status='interrupted', reason='cancelled by user'); self.write(); raise
            entry['seconds'] = round(time.monotonic()-start, 2)
        self.write()
        print(f"{entry['status'].upper():11} {name}  ({log.name})", flush=True)
        if entry['status'] in ('failed','blocked'):
            print(log.read_text(encoding='utf-8', errors='replace')[-4000:], flush=True)
        return entry['status']


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--node-only', action='store_true', help='only run dependency-free Node regressions')
    parser.add_argument('--offline', action='store_true', help='pass --offline to Cargo (requires cached dependencies)')
    args = parser.parse_args()
    base = ROOT / 'target/native-validation'; base.mkdir(parents=True, exist_ok=True)
    folder = Path(tempfile.mkdtemp(prefix='run-', dir=base))
    version = json.loads((ROOT/'package.json').read_text(encoding='utf-8'))['version']
    v = Validation(folder, version, 'node-only' if args.node_only else 'native-offline' if args.offline else 'native')
    print(f'Report directory: {folder}', flush=True)
    def stage(name, commands, **kwargs): return v.stage(name, commands, **kwargs)
    stage('01-node', [([sys.executable,'scripts/verificar.py'], ROOT), ([sys.executable,'scripts/test-validation.py'],ROOT)])
    native = not args.node_only
    stage('02-toolchain', [(['rustc','--version'],ROOT),(['cargo','--version'],ROOT)], enabled=native)
    # Only direct Rust tests here: avoid repeating Node regression suite.
    stage('03-core', [([sys.executable,'scripts/verificar.py','--core-only'],ROOT)], enabled=native, requires=('02-toolchain',))
    workspace = folder/'workspace'; target = folder/'build'
    if native and v.report['stages'][-1]['status']=='passed':
        try:
            v.report['engine_source_sha256'] = prepare_workspace(ROOT, workspace); v.write()
        except OSError as exc:
            v.report['preparation_error'] = str(exc); v.write()
            print(f'BLOCKED: cannot prepare isolated engine: {exc}', file=sys.stderr)
    prepared = 'engine_source_sha256' in v.report
    def cargo(*args):
        return (['cargo',*args,'--manifest-path',workspace/'Cargo.toml','--target-dir',target,*(['--offline'] if args_offline else [])],workspace)
    args_offline = args.offline
    stage('04-cargo-engine', [cargo('test','--workspace','--features','flush-engine/wire')], enabled=native and prepared, requires=('03-core',))
    lock = workspace/'Cargo.lock'
    if lock.is_file(): v.report['cargo_lock_sha256']=hashlib.sha256(lock.read_bytes()).hexdigest();v.write()
    stage('05-build-hosts', [cargo('build','--locked','-p','flush-engine','--features','wire','--examples'),cargo('build','--locked','-p','flush-render','--example','headless')], enabled=native, requires=('04-cargo-engine',))
    suffix='.exe' if os.name=='nt' else ''
    host=target/'debug/examples'/('bridge_host'+suffix); export=target/'debug/examples'/('export_png'+suffix); render=target/'debug/examples'/('headless'+suffix)
    comparisons=[]
    for count,frame,mode in ((1000,0,'static'),(100,10,'animated'),(10000,239,'animated')):
        output=folder/f'reference-{count}-{frame}.png'
        comparisons.extend([([render,ROOT/'fixtures/lab/escena-base.json',output,count,frame,mode],ROOT),(['node','scripts/render-reference.mjs','--compare',output,count,frame,mode],ROOT)])
    stage('06-reference-png',comparisons,enabled=native,requires=('05-build-hosts',))
    stage('07-bridge-hierarchy', [(['node','scripts/test-bridge-native.mjs',host],ROOT)], enabled=native, requires=('05-build-hosts',))
    stage('08-persistence', [(['node','scripts/test-persistence-native.mjs',host],ROOT), (['node','scripts/test-pen-native.mjs',host],ROOT)], enabled=native, requires=('05-build-hosts',))
    fixture=folder/'dos-claves.flush'
    stage('09-animation-export', [(['node','scripts/test-animation-native.mjs',host,export,fixture],ROOT)], enabled=native, requires=('05-build-hosts',))
    required=[s for s in v.report['stages'] if native or s['name']=='01-node']
    success=all(s['status']=='passed' for s in required)
    v.report['automated_result']='passed' if success else 'incomplete';v.report['finished_utc']=time.strftime('%Y-%m-%dT%H:%M:%SZ',time.gmtime())
    if fixture.is_file() and v.report['stages'][-1]['status']=='passed':
        v.report['fixture']=str(fixture);v.report['fixture_sha256']=hashlib.sha256(fixture.read_bytes()).hexdigest()
        v.report['editor_command']=subprocess.list2cmdline(['npm','run','dev','--','--engine',str(host),'--engine-write','--project',str(fixture)])
        print('Launch editor with validated test fixture:\n'+v.report['editor_command'],flush=True)
    v.write();print(f"Automated result: {v.report['automated_result']}. Manual gates remain open.\nReport: {folder/'report.json'}",flush=True)
    return 0 if success else 1

if __name__=='__main__':
    raise SystemExit(main())
