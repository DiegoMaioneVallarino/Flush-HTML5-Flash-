#!/usr/bin/env python3
"""Verify available A01 assets and regressions. No network or third-party packages."""
import argparse,csv,json,shutil,subprocess,sys,tempfile
from pathlib import Path
ROOT=Path(__file__).resolve().parents[1]
def verify_core():
 # These crates have no third-party dependencies. Direct rustc avoids resolving
 # all of the experimental desktop workspace's external packages.
 rustc=shutil.which('rustc')
 if not rustc:sys.exit('BLOCKED: rustc unavailable; core Rust tests not executed')
 with tempfile.TemporaryDirectory() as tmp:
  work=Path(tmp);suffix='.exe' if sys.platform=='win32' else ''
  types='engine/crates/flush-types/src/lib.rs';math='engine/crates/flush-math/src/lib.rs'
  lib=work/'libflush_types.rlib';types_test=work/('types_test'+suffix);math_test=work/('math_test'+suffix)
  def compile(*args):subprocess.run([rustc,'--edition=2021',*map(str,args)],cwd=ROOT,check=True)
  compile('--crate-name','flush_types','--test',types,'-o',types_test)
  subprocess.run([str(types_test)],cwd=ROOT,check=True)
  compile('--crate-name','flush_types','--crate-type','rlib',types,'-o',lib)
  compile('--crate-name','flush_math','--test',math,'--extern',f'flush_types={lib}','-L',f'dependency={work}','-o',math_test)
  subprocess.run([str(math_test)],cwd=ROOT,check=True)
  mathlib=work/'libflush_math.rlib';assetslib=work/'libflush_assets.rlib'
  assets='engine/crates/flush-assets/src/lib.rs';document='engine/crates/flush-document/src/lib.rs'
  compile('--crate-name','flush_math','--crate-type','rlib',math,'--extern',f'flush_types={lib}','-L',f'dependency={work}','-o',mathlib)
  compile('--crate-name','flush_assets','--test',assets,'--extern',f'flush_types={lib}','-L',f'dependency={work}','-o',work/('assets_test'+suffix))
  subprocess.run([str(work/('assets_test'+suffix))],cwd=ROOT,check=True)
  compile('--crate-name','flush_assets','--crate-type','rlib',assets,'--extern',f'flush_types={lib}','-L',f'dependency={work}','-o',assetslib)
  geom='engine/crates/flush-geometry/src/lib.rs';geomlib=work/'libflush_geometry.rlib'
  compile('--crate-name','flush_geometry','--test',geom,'--extern',f'flush_types={lib}','-L',f'dependency={work}','-o',work/('geometry_test'+suffix))
  subprocess.run([str(work/('geometry_test'+suffix))],cwd=ROOT,check=True)
  compile('--crate-name','flush_geometry','--crate-type','rlib',geom,'--extern',f'flush_types={lib}','-L',f'dependency={work}','-o',geomlib)
  compile('--crate-name','regions_test','--test','engine/crates/flush-geometry/tests/regions.rs','--extern',f'flush_types={lib}','--extern',f'flush_geometry={geomlib}','-L',f'dependency={work}','-o',work/('regions_test'+suffix))
  subprocess.run([str(work/('regions_test'+suffix))],cwd=ROOT,check=True)
  compile('--crate-name','svg_roundtrip_test','--test','engine/crates/flush-export/tests/svg_roundtrip.rs','--extern',f'flush_types={lib}','--extern',f'flush_geometry={geomlib}','-L',f'dependency={work}','-o',work/('svg_roundtrip_test'+suffix))
  subprocess.run([str(work/('svg_roundtrip_test'+suffix))],cwd=ROOT,check=True)
  anim='engine/crates/flush-animation/src/lib.rs';animlib=work/'libflush_animation.rlib'
  compile('--crate-name','flush_animation','--test',anim,'--extern',f'flush_types={lib}','-L',f'dependency={work}','-o',work/('animation_test'+suffix))
  subprocess.run([str(work/('animation_test'+suffix))],cwd=ROOT,check=True)
  compile('--crate-name','flush_animation','--crate-type','rlib',anim,'--extern',f'flush_types={lib}','-L',f'dependency={work}','-o',animlib)
  compile('--crate-name','flush_document','--test',document,'--extern',f'flush_animation={animlib}','--extern',f'flush_geometry={geomlib}','--extern',f'flush_types={lib}','--extern',f'flush_math={mathlib}','--extern',f'flush_assets={assetslib}','-L',f'dependency={work}','-o',work/('document_test'+suffix))
  subprocess.run([str(work/('document_test'+suffix))],cwd=ROOT,check=True)
  doclib=work/'libflush_document.rlib';cmdlib=work/'libflush_commands.rlib';commands='engine/crates/flush-commands/src/lib.rs'
  deps=['--extern',f'flush_animation={animlib}','--extern',f'flush_geometry={geomlib}','--extern',f'flush_types={lib}','--extern',f'flush_math={mathlib}','--extern',f'flush_assets={assetslib}','-L',f'dependency={work}']
  compile('--crate-name','flush_document','--crate-type','rlib',document,*deps,'-o',doclib)
  compile('--crate-name','flush_commands','--crate-type','rlib',commands,*deps,'--extern',f'flush_document={doclib}','-o',cmdlib)
  compile('--crate-name','commands_undo_test','--test','engine/crates/flush-commands/tests/undo.rs',*deps,'--extern',f'flush_document={doclib}','--extern',f'flush_commands={cmdlib}','-o',work/('commands_test'+suffix))
  subprocess.run([str(work/('commands_test'+suffix))],cwd=ROOT,check=True)
  compile('--crate-name','drw_command_test','--test','engine/crates/flush-commands/tests/drw.rs',*deps,'--extern',f'flush_document={doclib}','--extern',f'flush_commands={cmdlib}','-o',work/('drw_command_test'+suffix))
  subprocess.run([str(work/('drw_command_test'+suffix))],cwd=ROOT,check=True)
  compile('--crate-name','geometry_command_test','--test','engine/crates/flush-commands/tests/geometry.rs',*deps,'--extern',f'flush_document={doclib}','--extern',f'flush_commands={cmdlib}','-o',work/('geometry_command_test'+suffix))
  subprocess.run([str(work/('geometry_command_test'+suffix))],cwd=ROOT,check=True)
  compile('--crate-name','flush_engine','--test','engine/crates/flush-engine/src/lib.rs',*deps,'--extern',f'flush_document={doclib}','--extern',f'flush_commands={cmdlib}','-o',work/('engine_test'+suffix))
  subprocess.run([str(work/('engine_test'+suffix))],cwd=ROOT,check=True)
  englib=work/'libflush_engine.rlib'
  compile('--crate-name','flush_engine','--crate-type','rlib','engine/crates/flush-engine/src/lib.rs',*deps,'--extern',f'flush_document={doclib}','--extern',f'flush_commands={cmdlib}','-o',englib)
  compile('--crate-name','nesting_test','--test','engine/crates/flush-engine/tests/anidacion.rs',*deps,'--extern',f'flush_document={doclib}','--extern',f'flush_commands={cmdlib}','--extern',f'flush_engine={englib}','-o',work/('nesting_test'+suffix))
  subprocess.run([str(work/('nesting_test'+suffix))],cwd=ROOT,check=True)
  compile('--crate-name','buckle_test','--test','engine/crates/flush-engine/tests/hebilla.rs',*deps,'--extern',f'flush_document={doclib}','--extern',f'flush_commands={cmdlib}','--extern',f'flush_engine={englib}','-o',work/('buckle_test'+suffix))
  subprocess.run([str(work/('buckle_test'+suffix))],cwd=ROOT,check=True)
 print('PASS: core Rust tests (types, math, assets, geometry, animation, document, commands, engine), no external package resolution. JSON/wire features excluded.')

def main():
 parser=argparse.ArgumentParser();parser.add_argument('--native',action='store_true',help='compile native labs; requires installed dependencies/toolchain');parser.add_argument('--core',action='store_true',help='compile and test types, math, assets, document, commands and engine without JSON/wire dependencies with rustc');parser.add_argument('--core-only',action='store_true',help='only direct Rust tests; skip Node regressions');args=parser.parse_args()
 if args.core_only:
  if args.core or args.native:parser.error('--core-only cannot be combined with --core/--native')
  verify_core();return
 scene=json.loads((ROOT/'fixtures/lab/escena-base.json').read_text(encoding='utf-8'))
 assert scene['width']==960 and scene['height']==540 and scene['counts']==[100,1000,10000]
 assert scene['warmupFrames']==120 and scene['sampleFrames']==300
 for name in ('egui','slint','tauri-react','electron-react'):
  assert (ROOT/'apps/playground'/name/'README.md').is_file()
 with (ROOT/'benchmarks/lab/resultados.csv').open(newline='',encoding='utf-8') as f:
  rows=csv.DictReader(f);assert {'candidate','backend','metric','status','evidence'}<=set(rows.fieldnames or [])
  for row in rows:
   if row['status']=='measured':assert row['evidence'] and row['samples'] and row['p50']
 for script in ('test-docks.mjs','test-contracts.mjs','test-lab.mjs','test-render.mjs','test-bridge.mjs','test-geometry.mjs','test-selection.mjs','test-persistence.mjs','test-transform.mjs','test-animation.mjs','test-first-animation.mjs','test-pen.mjs','test-direct-selection.mjs','test-shapes.mjs','test-freehand.mjs','test-fill.mjs','test-knife.mjs','test-eraser.mjs','test-line.mjs','test-stroke.mjs','test-width.mjs','test-gradient.mjs','test-eyedropper.mjs','test-swatches.mjs','test-brushes.mjs','test-art-layers.mjs','test-text.mjs','test-svg.mjs','test-xsheet.mjs'):
  subprocess.run(['node','--test',f'scripts/{script}'],cwd=ROOT,check=True)
 if args.core or args.native:verify_core()
 else:print('SKIPPED: core Rust compilation; use --core.')
 if args.native:
  if not shutil.which('cargo'):sys.exit('BLOCKED: cargo unavailable')
  subprocess.run(['cargo','test','-p','flush-export','-p','flush-animation','-p','flush-io','-p','flush-geometry','-p','flush-render','-p','flush-document','-p','flush-commands','-p','flush-engine','-p','flush-lab-egui','-p','flush-lab-slint'],cwd=ROOT,check=True)
  with tempfile.TemporaryDirectory() as tmp:
   for count,frame,mode in ((1000,0,'static'),(100,10,'animated'),(10000,239,'animated')):
    output=str(Path(tmp)/f'{count}-{frame}.png')
    subprocess.run(['cargo','run','-p','flush-render','--example','headless','--','fixtures/lab/escena-base.json',output,str(count),str(frame),mode],cwd=ROOT,check=True)
    subprocess.run(['node','scripts/render-reference.mjs','--compare',output,str(count),str(frame),mode],cwd=ROOT,check=True)
 else:print('SKIPPED: Cargo/JSON/renderer tests and desktop-host runs; use --native for Cargo tests.')
 print('PASS: available fixture and regression checks; no hardware benchmark certification.')
if __name__=='__main__':main()
