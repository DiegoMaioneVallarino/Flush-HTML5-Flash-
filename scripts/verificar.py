#!/usr/bin/env python3
"""Verify available A01 assets and regressions. No network or third-party packages."""
import argparse,csv,json,shutil,subprocess,sys,tempfile
from pathlib import Path
ROOT=Path(__file__).resolve().parents[1]
def main():
 parser=argparse.ArgumentParser();parser.add_argument('--native',action='store_true',help='compile native labs; requires installed dependencies/toolchain');args=parser.parse_args()
 scene=json.loads((ROOT/'fixtures/lab/escena-base.json').read_text(encoding='utf-8'))
 assert scene['width']==960 and scene['height']==540 and scene['counts']==[100,1000,10000]
 assert scene['warmupFrames']==120 and scene['sampleFrames']==300
 for name in ('egui','slint','tauri-react','electron-react'):
  assert (ROOT/'apps/playground'/name/'README.md').is_file()
 with (ROOT/'benchmarks/lab/resultados.csv').open(newline='',encoding='utf-8') as f:
  rows=csv.DictReader(f);assert {'candidate','backend','metric','status','evidence'}<=set(rows.fieldnames or [])
  for row in rows:
   if row['status']=='measured':assert row['evidence'] and row['samples'] and row['p50']
 for script in ('test-docks.mjs','test-contracts.mjs','test-lab.mjs','test-render.mjs'):
  subprocess.run(['node','--test',f'scripts/{script}'],cwd=ROOT,check=True)
 if args.native:
  if not shutil.which('cargo'):sys.exit('BLOCKED: cargo unavailable')
  subprocess.run(['cargo','test','-p','flush-render','-p','flush-lab-egui','-p','flush-lab-slint'],cwd=ROOT,check=True)
  with tempfile.TemporaryDirectory() as tmp:
   for count,frame,mode in ((1000,0,'static'),(100,10,'animated'),(10000,239,'animated')):
    output=str(Path(tmp)/f'{count}-{frame}.png')
    subprocess.run(['cargo','run','-p','flush-render','--example','headless','--','fixtures/lab/escena-base.json',output,str(count),str(frame),mode],cwd=ROOT,check=True)
    subprocess.run(['node','scripts/render-reference.mjs','--compare',output,str(count),str(frame),mode],cwd=ROOT,check=True)
 else:print('SKIPPED: native compilation and desktop-host runs; use --native for Rust tests.')
 print('PASS: available fixture and regression checks; no hardware benchmark certification.')
if __name__=='__main__':main()
