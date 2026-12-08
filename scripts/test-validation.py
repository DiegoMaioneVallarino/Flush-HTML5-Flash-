"""Dependency-free tests of the validation orchestration, not Rust tests."""
import importlib.util
from pathlib import Path
import sys
import tempfile
import unittest
import json

spec=importlib.util.spec_from_file_location('validate_native',Path(__file__).with_name('validate-native.py'))
m=importlib.util.module_from_spec(spec);spec.loader.exec_module(m)

class RunnerTests(unittest.TestCase):
    def test_reports_success_failure_and_dependency_skip(self):
        with tempfile.TemporaryDirectory() as tmp:
            p=Path(tmp);v=m.Validation(p,'test','test')
            self.assertEqual(v.stage('ok',[([sys.executable,'-c','print("real output")'],p)]),'passed')
            self.assertEqual(v.stage('bad',[([sys.executable,'-c','raise SystemExit(7)'],p)]),'failed')
            self.assertEqual(v.stage('skip',[([sys.executable,'-c','raise Exception()'],p)],requires=('bad',)),'skipped')
            r=json.loads((p/'report.json').read_text());self.assertEqual(r['stages'][1]['commands'][0]['exit_code'],7)
            self.assertIn('real output',(p/'ok.log').read_text());self.assertEqual(r['stages'][2]['commands'],[])
    def test_missing_executable_and_disabled(self):
        with tempfile.TemporaryDirectory() as tmp:
            p=Path(tmp);v=m.Validation(p,'test','test')
            self.assertEqual(v.stage('blocked',[([p/'nonexistent'],p)]),'blocked')
            self.assertEqual(v.stage('disabled',[],enabled=False),'skipped')
    def test_workspace_only_engine_and_hash_changes(self):
        with tempfile.TemporaryDirectory() as tmp:
            p=Path(tmp);src=p/'source';src.mkdir();(src/'rust-toolchain.toml').write_text('[toolchain]\nchannel="stable"\n')
            for crate in m.CRATES:
                d=src/'engine/crates'/crate;d.mkdir(parents=True);(d/'Cargo.toml').write_text(crate)
            (src/'fixtures/lab').mkdir(parents=True);(src/'fixtures/lab/escena-base.json').write_text('{}')
            (src/'fixtures/svg').mkdir(parents=True);(src/'fixtures/svg/v04-subset.svg').write_text('<svg/>')
            (src/'apps').mkdir();(src/'apps/personal.txt').write_text('excluded')
            h=m.prepare_workspace(src,p/'copy1');self.assertFalse((p/'copy1/apps').exists());self.assertTrue((p/'copy1/fixtures/lab/escena-base.json').is_file());self.assertEqual((p/'copy1/fixtures/svg/v04-subset.svg').read_text(),'<svg/>');self.assertIn('flush-engine',(p/'copy1/Cargo.toml').read_text())
            self.assertEqual(h,m.prepare_workspace(src,p/'copy2'))
            (src/'engine/crates/flush-engine/Cargo.toml').write_text('change')
            self.assertNotEqual(h,m.prepare_workspace(src,p/'copy3'))
    def test_timeout(self):
        with tempfile.TemporaryDirectory() as tmp:
            p=Path(tmp);v=m.Validation(p,'test','test')
            self.assertEqual(v.stage('timeout',[([sys.executable,'-c','import time;time.sleep(3)'],p)],timeout=.1),'failed')
            self.assertIn('timeout',v.report['stages'][0]['reason'])
if __name__=='__main__': unittest.main()
