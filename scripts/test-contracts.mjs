import test from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
const root=fileURLToPath(new URL('..',import.meta.url));
const read=p=>fs.readFileSync(path.join(root,p),'utf8');
const inventory=read('docs/PROJECT_STRUCTURE.md');
const spec=read('docs/ENGINEERING_SPEC.md');
const registry=JSON.parse(read('docs/specs/comandos.json'));
const byId=new Map(registry.commands.map(c=>[c.id,c]));
const indexed=[...inventory.split('## Índice de comandos por fichero')[1].matchAll(/^\| ([A-Z]+-\d{3}) \| (.*?) \|$/gm)].map(m=>[m[1],m[2]]);
const a00=inventory.split('### A00 · Especificación')[1].split('### A01')[0];
const a00Paths=[...a00.matchAll(/^\| `([^`]+)` \|/gm)].map(m=>m[1]);
const knownPaths=new Set([...inventory.matchAll(/^\| `([^`]+)` \|/gm)].map(m=>m[1]));
test('A00: todas las rutas exigidas existen y tienen contenido',()=>{assert.equal(a00Paths.length,19);for(const p of a00Paths){assert.ok(read(p).trim().length>50,p)}});
test('255 IDs y nombres exactos, sin duplicados ni familias nuevas',()=>{assert.equal(indexed.length,255);assert.equal(registry.commands.length,255);assert.equal(byId.size,255);assert.equal(new Set(registry.commands.map(c=>c.family)).size,20);assert.deepEqual(registry.commands.map(c=>[c.id,c.name]),indexed);});
test('Todos los IDs del inventario existen en especificación con el mismo nombre',()=>{const section=spec.split('## 16 ·')[1].split('## 26 ·')[0];const source=new Map([...section.matchAll(/\b([A-Z]+-\d{3}) \| ([^|]+) \|/g)].map(m=>[m[1],m[2].trim()]));assert.equal(source.size,255);for(const [id,name] of indexed)assert.equal(source.get(id),name,id)});
test('Cada operación tiene hito, handler y flujo de aceptación previstos en inventario',()=>{for(const c of registry.commands){assert.match(c.milestone,/^V(0[1-9]|1[0-8])$/);assert.ok(knownPaths.has(c.handler),c.id);assert.equal(c.handler,`engine/crates/flush-commands/src/${c.family.toLowerCase()}.rs`);assert.ok(knownPaths.has(c.acceptance.flow),c.id);assert.ok(c.acceptance.flow.includes(c.milestone.toLowerCase()+'-'),c.id);assert.equal(c.acceptance.testId,c.id+'.acceptance');assert.ok(c.contexts.length&&c.uiAccess.length&&c.acceptance.family&&c.acceptance.success&&c.acceptance.failure);assert.ok(c.documentation);}});
test('Clases, permisos e historial respetan separación de documento/sesión/vista/job',()=>{for(const c of registry.commands){assert.ok(Object.hasOwn(registry.commandClasses,c.commandClass),c.id);assert.equal(c.undoable,c.history==='patch');if(c.commandClass==='D')assert.ok(c.permissions.includes('editDocument'),c.id);else assert.equal(c.history,'none',c.id);if(c.history==='historyNavigation')assert.ok(['EDT-001','EDT-002','EDT-010'].includes(c.id));if(['S','V','P'].includes(c.commandClass))assert.ok(!c.permissions.includes('editDocument'),c.id);}});
test('Campos declarados, tipos conocidos o diferidos explícitamente, enums cerrados',()=>{for(const c of registry.commands){assert.equal(c.payload.rejectUnknownFields,true);const keys=new Set();let pending=false;for(const f of c.payload.fields){assert.ok(!keys.has(f.name),c.id);keys.add(f.name);assert.equal(typeof f.required,'boolean');assert.equal(typeof f.nullable,'boolean');assert.equal(typeof f.array,'boolean');if(f.type==='enum'){assert.ok(f.values.length>1);assert.equal(new Set(f.values).size,f.values.length);}else{assert.ok(Object.hasOwn(registry.types,f.type),`${c.id}: ${f.type}`);pending ||= registry.types[f.type].status==='pending-definition';}}assert.equal(c.payload.status,pending?'draft-domain-types':'proposed',c.id);}});
test('TRF-001 y VEC-003 tienen contrato inicial explícito, no payload genérico',()=>{const trf=byId.get('TRF-001');assert.equal(trf.milestone,'V01');assert.equal(trf.commandClass,'D');assert.deepEqual(trf.payload.fields.map(x=>x.name),['targets','delta','space']);assert.equal(trf.payload.fields[0].type,'EntityAddress');assert.ok(trf.payload.fields[0].array);assert.deepEqual(trf.payload.fields[2].values,['scene','parent','local']);const vec=byId.get('VEC-003');assert.equal(vec.milestone,'V01');assert.ok(vec.payload.fields.some(x=>x.name==='kind'&&x.values.includes('rectangle')));assert.match(vec.notes,/V01 admite solo rectangle/);});
test('Las once ADR A00 están propuestas, con opciones, evidencia y reversión',()=>{const adrs=a00Paths.filter(p=>p.startsWith('docs/adr/'));assert.equal(adrs.length,11);for(const p of adrs){const t=read(p);assert.match(t,/Estado: Propuesto/);for(const title of ['Contexto','Opciones consideradas','Decisión propuesta','Consecuencias','Evidencia exigida','Reversión','Aprobación'])assert.ok(t.includes(title),`${p}: ${title}`);}});
test('No se anuncia aceptación final de los contratos ni de los gates',()=>{assert.equal(registry.status,'proposed-A00');for(const c of registry.commands){assert.equal(c.status,'planned');assert.equal(c.contractStatus,'proposed');assert.equal(c.acceptance.status,'planned');}assert.ok(read('docs/adr/0019-engine-bridge.md').includes('propuesta'));});

test('V01: eight types/math routes belong to original inventory and workspace',()=>{const paths=[...knownPaths].filter(p=>/^engine\/crates\/flush-(types|math)\//.test(p));assert.equal(paths.length,8);for(const p of paths)assert.ok(read(p).trim().length>30,p);const cargo=read('Cargo.toml');for(const n of ['flush-types','flush-math'])assert.ok(cargo.includes('engine/crates/'+n));});
test('V01: property IDs in Rust cover initial documented matrix (static check)',()=>{const t=read('engine/crates/flush-types/src/properties.rs');for(const id of ['transform.position','transform.depth','transform.rotation','transform.scale','transform.skew','transform.pivot','vector.rectangle.width','vector.rectangle.height','vector.rectangle.radii','appearance.fill','appearance.stroke','appearance.opacity','appearance.blendMode','appearance.visible','bounds.world'])assert.ok(t.includes('"'+id+'"'),id);});

test('V01: document and assets routes match inventory and workspace',()=>{const paths=[...knownPaths].filter(p=>/^engine\/crates\/flush-(document|assets)\//.test(p)&&!/\/(hierarchy|art_layers|drawings|symbols|camera|palette)\.rs$/.test(p));assert.equal(paths.length,7);for(const p of paths)assert.ok(read(p).trim().length>30,p);for(const n of ['flush-document','flush-assets'])assert.ok(read('Cargo.toml').includes('engine/crates/'+n));});
test('V01: document is independent of renderer and interface (static check)',()=>{const cargo=read('engine/crates/flush-document/Cargo.toml');for(const n of ['flush-math','flush-types','flush-assets'])assert.ok(cargo.includes(n));for(const n of ['flush-render','tauri','egui','slint'])assert.ok(!cargo.includes(n));assert.ok(read('engine/crates/flush-document/src/project.rs').includes('pub struct Project {data:ProjectSnapshot}'));});

test('V01: command kernel files match original inventory and workspace',()=>{const paths=['Cargo.toml','src/lib.rs','src/dispatch.rs','src/transaction.rs','src/history.rs','src/doc.rs','src/edt.rs','src/trf.rs','src/app.rs','tests/undo.rs'].map(p=>'engine/crates/flush-commands/'+p);for(const p of paths){assert.ok(knownPaths.has(p),p);assert.ok(read(p).trim().length>30,p);}assert.ok(read('Cargo.toml').includes('engine/crates/flush-commands'));assert.ok(read('scripts/verificar.py').includes('commands_test'));});
test('V01: typed command subset maps to catalog without claiming accepted tests',()=>{const runtime=registry.commands.filter(c=>c.runtime);assert.deepEqual(runtime.map(c=>c.id).sort(),['ANI-001','ANI-002','ANI-003','ANI-004','ANI-007','APP-001','APP-002','APP-003','APP-004','APP-005','APP-006','DOC-008','DOC-009','EDT-001','EDT-002','EDT-010','HIE-002','HIE-003','TIM-013','TRF-001','TRF-002','TRF-003','TRF-004','TRF-005','TRF-011','VEC-001','VEC-003','VEC-004','VEC-006','VEC-007','VEC-009','VEC-015','VEC-016','VEC-017']);for(const c of runtime){assert.equal(c.runtime.status,'code-pending-native-test');assert.equal(c.acceptance.status,'planned');const source=read(c.family==='DOC'||c.family==='EDT'?'engine/crates/flush-commands/src/dispatch.rs':'engine/crates/flush-commands/src/transaction.rs')+read('engine/crates/flush-commands/src/transaction.rs');assert.ok(source.includes('"'+c.id+'"'),c.id);}});


test('V04: authored path route belongs to inventory and is exported by geometry (static check)',()=>{const path='engine/crates/flush-geometry/src/paths.rs';assert.ok(knownPaths.has(path));const source=read(path);for(const name of ['VectorPath','WindingRule','CubicSegment','SplitRemap','split_segment','reverse_contour','move_vertex','validate'])assert.ok(source.includes(name),name);assert.match(read('engine/crates/flush-geometry/src/lib.rs'),/pub mod paths;/);assert.match(read('engine/crates/flush-geometry/Cargo.toml'),/flush-types = \{ path = "..\/flush-types" \}/);});
test('V04: geometry direct Rust build links typed IDs and prior document remains independent (static check)',()=>{const verifier=read('scripts/verificar.py');for(const flag of ["'--test',geom","'rlib',geom"]){const line=verifier.split('\n').find(l=>l.includes(flag));assert.ok(line?.includes("f'flush_types={lib}'"),flag);}const source=read('engine/crates/flush-document/src/entity.rs');assert.ok(source.includes('VectorPath'));assert.ok(!source.includes('flush_render'));});

test('V04: Bezier math stays in the existing paths module (static check)',()=>{
 const p='engine/crates/flush-geometry/src/paths.rs';assert.ok(knownPaths.has(p));const source=read(p);
 for(const name of ['CubicBezier','CurveBounds','CurveSample','derivative','second_derivative','unit_tangent','extrema','bounds','flatten','curve'])assert.ok(source.includes(name),name);
 assert.match(source,/pub fn curve\(&self, id: SegmentId\)/);assert.match(source,/let \(left,right\) = curve.split\(t\)\?/);
});
test('V04: flattening exposes explicit complexity and precision failures (static check)',()=>{
 const source=read('engine/crates/flush-geometry/src/paths.rs');
 for(const name of ['MAX_FLATTEN_EDGES','MAX_FLATTEN_DEPTH','InvalidTolerance','PrecisionLimit','chord_error_bound','collinear_backtracking_is_not_a_flat_chord','adaptive_samples_match_curve_and_error'])assert.ok(source.includes(name),name);
 assert.match(source,/pub struct CurveSample \{ pub t: f64, pub position: Vec2 \}/);
});

test('V04: intersection module and integration tests use inventory routes (static check)',()=>{
 for(const p of ['engine/crates/flush-geometry/src/regions.rs','engine/crates/flush-geometry/tests/regions.rs']){assert.ok(knownPaths.has(p));assert.ok(read(p).length>100);}
 assert.match(read('engine/crates/flush-geometry/src/lib.rs'),/pub mod regions;/);
 assert.match(read('scripts/verificar.py'),/regions_test.*--test.*flush-geometry\/tests\/regions\.rs/);
});
test('V04: intersection candidates expose uncertainty, limits and atomic subdivision (static check)',()=>{
 const source=read('engine/crates/flush-geometry/src/regions.rs');for(const n of ['ParameterRange','CurveContacts','Identical','Unresolved','BudgetExceeded','DegenerateCurve','residual','split_transverse_pair'])assert.ok(source.includes(n));
 assert.match(source,/let \(mut aa,mut bb\)=\(a\.clone\(\),b\.clone\(\)\)/);assert.match(source,/\*a=aa;\*b=bb;/);
});

test('V04: region arrangement remains derived, with source provenance and bounded topology (static check)',()=>{
 const source=read('engine/crates/flush-geometry/src/regions.rs');for(const n of ['RegionOptions','RegionArrangement','RegionFace','RegionCoverage','build_regions','RegionLocation','OverlappingEdges','AmbiguousTopology','MAX_REGION_INPUT','MAX_REGION_EDGES'])assert.ok(source.includes(n),n);
 assert.match(source,/pub fn build_regions\(paths:&\[&VectorPath\]/);assert.match(source,/pub geometry: GeometryId, pub segment: SegmentId/);assert.match(source,/pub t0: f64, pub t1: f64/);
});
test('V04: region acceptance cases are wired into existing geometry integration suite (static check)',()=>{
 const source=read('engine/crates/flush-geometry/tests/regions.rs');for(const n of ['region_from_four_open_paths','region_open_gap_no_face','region_crossing_dividers','region_even_odd_hole','region_nonzero_orientation','region_bow_tie','region_overlap_refused','region_curved_lens_provenance'])assert.ok(source.includes('fn '+n),n);
 assert.match(read('scripts/verificar.py'),/regions_test.*--test.*flush-geometry\/tests\/regions\.rs/);
});

test('V04: polygon boolean APIs remain derived and require explicit conversion (static check)',()=>{
 const source=read('engine/crates/flush-geometry/src/regions.rs');
 for(const name of ['BooleanOp','BooleanResult','BooleanEdge','boolean_paths','to_polygon_path','OpenOperand','required_ids'])assert.ok(source.includes(name),name);
 assert.match(source,/pub fn boolean_paths\(a: &VectorPath, b: &VectorPath/);
 assert.match(source,/selected\[2\*i\]=false; selected\[2\*i\+1\]=false/);
 assert.equal(byId.get('VEC-012').runtime,undefined);
});
test('V04: boolean geometry tests cover operations, holes, provenance and explicit rejection (static check)',()=>{
 const source=read('engine/crates/flush-geometry/tests/regions.rs');
 for(const name of ['boolean_union_cancels_internal_edges','boolean_intersection','boolean_difference_is_ordered','boolean_xor_two_lobes','boolean_nested_buckle','boolean_disconnected_and_empty','boolean_winding_operand_hole','boolean_provenance_and_chain','boolean_conversion_ids_and_immutability','boolean_refuses_unsupported_and_budget'])assert.ok(source.includes('fn '+name),name);
});

test('V04: PNG sequence consumes canonical mixed geometry rather than SVG strings (static check)',()=>{
 const e=read('engine/crates/flush-engine/src/export.rs');const s=read('engine/crates/flush-export/src/sequence.rs');
 for(const n of ['write_scene_sequence','DrawRow::Rectangle','DrawRow::Path','r.topology','r.width_profile'])assert.ok(e.includes(n),n);
 for(const n of ['raster_scene','paint_rect','paint_path','MAX_WORK','write_frames'])assert.ok(s.includes(n),n);
 assert.ok(!e.includes('vector path export not supported yet'));
});
test('V04: vector raster reference bounds work and tests winding, joins, alpha, and rollback (static check)',()=>{
 const v=read('engine/crates/flush-export/src/vector.rs'),t=read('engine/crates/flush-export/tests/vector_raster.rs');
 for(const n of ['MAX_EDGES','SAMPLES','curve.flatten','winding','join_hit','width_outline','checked_mul','MAX_WORK','GradientSpread::Reflect'])assert.ok(v.includes(n),n);
 for(const n of ['winding_and_holes','fractional_edge_and_transform','caps_and_joins','gradient_spread_and_profile','cubic_fill_and_mixed_order','rejects_unsupported_and_budget','failed_sequence_removes_partial_frames'])assert.ok(t.includes('fn '+n),n);
});

test('V04: all 27 inventory paths present, acceptance remains open (static check)',()=>{
 const section=inventory.split('### V04 ·')[1].split('### V05 ·')[0];
 const paths=[...section.matchAll(/^\| `([^`]+)` \|/gm)].map(m=>m[1]);
 assert.equal(paths.length,27);for(const p of paths){assert.ok(read(p).trim().length>50,p);}
 assert.match(read('tests/aceptacion/v04-hebilla.md'),/preparada, no aceptada/);
 assert.equal(byId.get('VEC-012').runtime,undefined);
});
test('V04: linked color resolution and buckle test are wired into native suites (static check)',()=>{
 const palette=read('engine/crates/flush-assets/src/palette.rs');
 for(const n of ['ColorSource','Linked','resolve','detach','Referenced','retired','MAX_SWATCH_IDS'])assert.ok(palette.includes(n),n);
 assert.match(read('engine/crates/flush-assets/src/lib.rs'),/pub mod palette;/);
 const t=read('engine/crates/flush-engine/tests/hebilla.rs');
 for(const n of ['BooleanOp::Difference','reserve_geometry_ids','to_polygon_path','Command::Undo','Command::Redo','archive::save','archive::load','raster_scene','export_saved','pixel(32,32)'])assert.ok(t.includes(n),n);
 assert.match(read('scripts/verificar.py'),/buckle_test.*--test.*flush-engine\/tests\/hebilla\.rs/);
 assert.match(read('scripts/validate-native.py'),/V04.*pending interactive acceptance/);
});

test('V05: isolated exposure engine follows half-open frame intervals and catalog scope (static check)',()=>{
 const e=read('engine/crates/flush-animation/src/exposure.rs');
 for(const n of ['ExposureGrid','ExposureTrack','ExposureContent','ExposureSample','DrawingScope','MAX_EXPOSURES_PER_TRACK','boundary_time','frame_floor','partition_point','WrongElement','MissingDrawing','resize_end','split','remove'])assert.ok(e.includes(n),n);
 assert.match(e,/frame >= e\.end/); assert.match(read('engine/crates/flush-animation/src/lib.rs'),/pub mod exposure;/);
 for(const id of ['DRW-005','DRW-006','DRW-007','DRW-008'])assert.equal(byId.get(id).runtime,undefined);
});
test('V05: exposure native unit cases cover holds, blanks, references, boundaries and rejected edits (static check)',()=>{
 const e=read('engine/crates/flush-animation/src/exposure.rs');
 for(const n of ['hold_blank_gap_and_boundaries','exact_rational_subframe_seek','sorted_insertion_and_overlap_atomic','membership_and_dangling_references','split_preserves_left_id_and_shared_drawing','resize_without_ripple_and_remove','grid_and_budget_limits','independent_tracks_share_drawing_without_geometry_copy'])assert.ok(e.includes('fn '+n),n);
 assert.match(read('scripts/verificar.py'),/--test',anim/);
});

test('V05: Element owns drawing scope and uses explicit geometry remapping (static check)',()=>{
 const d=read('engine/crates/flush-document/src/drawings.rs');
 for(const token of ['pub struct Element','pub struct Drawing','DrawingScope','pub fn duplicate','pub fn replace_art_layers','pub fn resolve_frame','DrawingError::ReferencedDrawing','DrawingError::GeometryAlreadyOwned','remap_geometry','self.retired.insert(id)']) assert.ok(d.includes(token),token);
 assert.match(read('engine/crates/flush-document/src/lib.rs'),/pub mod drawings;/);
 assert.match(read('engine/crates/flush-document/src/art_layers.rs'),/fn remap_geometry/);
});
test('V05: drawing native cases include shared tracks, copy, stale references and removal (static check)',()=>{
 const d=read('engine/crates/flush-document/src/drawings.rs');
 for(const token of ['catalog_create_rename_and_retire','shared_tracks_resolve_same_drawing_and_rename','resolves_blank_gap_and_wrong_element','surfaces_validate_resource_existence_and_unique_geometry','duplicate_preserves_surface_order_flags_and_distinct_geometry','invalid_duplicate_mapping_is_atomic','deletion_rejects_shared_exposures_then_allows_explicit_blank','stale_reference_detected_and_local_budget']) assert.ok(d.includes('fn '+token),token);
 assert.match(read('scripts/verificar.py'),/compile\('--crate-name','flush_document','--test'/);
});

test('V05: experimental DRW commands reuse drawing and exposure models without claiming Project registration (static check)',()=>{
 const d=read('engine/crates/flush-commands/src/drw.rs');
 for(let i=1;i<=9;i++){const id='DRW-'+String(i).padStart(3,'0');assert.ok(d.includes('"'+id+'"'),id);assert.equal(byId.get(id).runtime,undefined);}
 for(const n of ['DrawingSession','DrawingState','next.validate','used_drawings','used_exposures','MAX_HISTORY','PermissionDenied','StaleRevision','next.element.remove(id,&next.tracks)'])assert.ok(d.includes(n),n);
 assert.match(read('engine/crates/flush-commands/src/lib.rs'),/pub mod drw;/);
});
test('V05: DRW native tests cover reversible drawing and exposure operations and failed edits (static check)',()=>{
 const t=read('engine/crates/flush-commands/tests/drw.rs');
 for(const n of ['create_rename_delete_history','shared_exposure_protects_deletion','split_extend_substitute_clear_preserve_timing','rejected_operations_do_not_consume_ids_or_history','stale_permissions_context_and_noop','branched_history_never_reuses_drawing_or_exposure_id','duplicate_uses_explicit_geometry_resources','session_rejects_duplicate_tracks_and_exposure_ids','history_has_bounded_retention'])assert.ok(t.includes('fn '+n),n);
 assert.match(read('scripts/verificar.py'),/drw_command_test.*--test.*flush-commands\/tests\/drw\.rs/);
});
