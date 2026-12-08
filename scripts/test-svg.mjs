import test from 'node:test';import assert from 'node:assert/strict';import fs from 'node:fs';
const read=f=>fs.readFileSync(f,'utf8');
// Structural checks only. Rust codec behavior is tested by svg_roundtrip.rs.
test('SVG codecs and detached vector interchange are registered in native crates',()=>{
 for(const name of ['flush-io','flush-export']){assert.match(read(`engine/crates/${name}/src/lib.rs`),/pub mod svg;/);assert.match(read(`engine/crates/${name}/Cargo.toml`),/flush-geometry = \{ path = "\.\.\/flush-geometry" \}/);}
 assert.match(read('engine/crates/flush-geometry/src/lib.rs'),/pub mod interchange;/);assert.match(read('engine/crates/flush-io/src/svg.rs'),/pub fn import_svg/);assert.match(read('engine/crates/flush-export/src/svg.rs'),/pub fn export_svg/);
});
test('SVG fixture and native test harness are included in direct core and Cargo paths',()=>{
 const s=read('fixtures/svg/v04-subset.svg');assert.match(s,/<svg xmlns="http:\/\/www.w3.org\/2000\/svg"/);assert.match(s,/fill-rule="evenodd"/);assert.match(s,/transform="matrix\(/);assert.equal((s.match(/<(?:path|rect|polygon|line|polyline)\b/g)||[]).length,6);
 const t=read('engine/crates/flush-export/tests/svg_roundtrip.rs');assert.match(t,/include_str!\("\.\.\/\.\.\/\.\.\/\.\.\/fixtures\/svg\/v04-subset.svg"\)/);assert.match(read('scripts/verificar.py'),/svg_roundtrip_test/);assert.equal((t.match(/#\[test\]/g)||[]).length,10);
});
test('example refuses reported loss and existing destinations; interchange is not wired to editor commands',()=>{
 const s=read('engine/crates/flush-export/examples/svg_roundtrip.rs');assert.match(s,/if !result.losses.is_empty\(\)/);assert.match(s,/create_new\(true\)/);assert.ok(s.indexOf('if !result.losses.is_empty()')<s.indexOf('create_new(true)'));assert.match(read('engine/crates/flush-export/Cargo.toml'),/\[dev-dependencies\][\s\S]*flush-io/);assert.doesNotMatch(read('engine/crates/flush-engine/src/wire.rs'),/import_svg|export_svg/);
});
