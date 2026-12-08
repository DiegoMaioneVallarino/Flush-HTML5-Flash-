//! V04 acceptance slice: explicit boolean bake, document, history, archive and PNG.
//! VEC-012 is NOT implemented; this test uses the isolated geometry API and the
//! document allocator on a disposable project, then exercises actual commands.
use flush_commands::{Access, Command, Context, Dispatcher, Edit, Envelope};
use flush_document::{Appearance, ComponentMap, EntityKind, PositiveRational, Project, SceneSettings};
use flush_geometry::{boolean_paths, BooleanOp, Contour, CubicSegment, RegionOptions, VectorPath, Vertex, WindingRule};
use flush_types::{Color, CompositionId, EntityAddress, EntityId, GeometryId, Paint, ProjectId, SegmentId, Vec2, VertexId};
use flush_engine::{Data, Query, Session};

const GOLD: Color = Color { r: 1., g: 0.75, b: 0.25, a: 1. };
const BLUE: Color = Color { r: 0., g: 0.5, b: 1., a: 1. };
fn rectangle(project: &mut Project, x:f64,y:f64,w:f64,h:f64) -> VectorPath {
    let base=project.reserve_geometry_ids(9).unwrap();
    let points=[(x,y),(x+w,y),(x+w,y+h),(x,y+h)];
    let vertices=points.into_iter().enumerate().map(|(i,(x,y))|Vertex{id:VertexId::from_u128(base+1+i as u128).unwrap(),position:Vec2::new(x,y)}).collect::<Vec<_>>();
    let segments=(0..4).map(|i|CubicSegment::line(SegmentId::from_u128(base+5+i as u128).unwrap(),vertices[i],vertices[(i+1)%4])).collect();
    VectorPath::new(GeometryId::from_u128(base).unwrap(),WindingRule::NonZero,vec![Contour{closed:true,vertices,segments}]).unwrap()
}
fn fixture() -> (Project,CompositionId,EntityId) {
    let mut p=Project::new(ProjectId::from_u128(123).unwrap(),"V04 Hebilla".into(),SceneSettings::from_frames(64,64,PositiveRational::new(24,1).unwrap(),24).unwrap()).unwrap();
    let c=p.scene_order()[0]; let l=p.composition(c).unwrap().layer_order[0];
    let outer=rectangle(&mut p,8.,8.,48.,48.); let inner=rectangle(&mut p,24.,24.,16.,16.);
    let before=(outer.clone(),inner.clone());
    let cut=boolean_paths(&outer,&inner,BooleanOp::Difference,RegionOptions::default()).unwrap();
    assert_eq!((outer,inner),before); assert!((cut.area()-2048.).abs()<1e-6);
    assert_eq!(cut.rings().len(),2); assert_eq!(cut.rings().iter().filter(|r|r.is_hole()).count(),1);
    let base=p.reserve_geometry_ids(cut.required_ids() as u128).unwrap();
    let path=cut.to_polygon_path(base).unwrap().unwrap(); assert_eq!(path.contours().len(),2);
    let e=p.create_entity(c,l,"Hebilla".into(),EntityKind::Object,ComponentMap{vector_path:Some(path),appearance:Some(Appearance{fill:Paint::Solid(GOLD),..Default::default()}),..Default::default()}).unwrap();
    p.validate().unwrap(); (p,c,e)
}
fn send(d:&mut Dispatcher, command:Command) {
    let envelope=Envelope{request_id:1,project_id:d.project().id(),expected_revision:d.revision(),command};
    d.dispatch(envelope,Access{read_document:true,edit_document:true,context:Context::Object}).unwrap();
}
fn recolor(p:Project,c:CompositionId,e:EntityId)->Project {
    let mut d=Dispatcher::new(p).unwrap(); let original=d.project().clone();
    send(&mut d,Command::Edit(Edit::Fill{targets:vec![EntityAddress{root:c,entity:e,instance_path:vec![]}],fill:Paint::Solid(BLUE)}));
    let edited=d.project().clone(); assert_ne!(original,edited);
    assert_eq!(original.entity(c,e).unwrap().components.vector_path,edited.entity(c,e).unwrap().components.vector_path);
    send(&mut d,Command::Undo); assert_eq!(d.project(),&original);
    send(&mut d,Command::Redo); assert_eq!(d.project(),&edited); edited
}
#[test]
fn buckle_difference_materialization_and_reversible_appearance() {
    let (p,c,e)=fixture(); let edited=recolor(p,c,e);
    let s=Session::new(1,edited).unwrap();
    let Data::Geometry{rows}=s.query(1,Query::Geometry{composition:c},Access{read_document:true,edit_document:false,context:Context::Project}).unwrap().data else {panic!("expected geometry")};
    assert_eq!(rows.len(),1); assert_eq!(rows[0].id,e); assert_eq!(rows[0].appearance.fill,Paint::Solid(BLUE));
    assert_eq!(rows[0].topology.as_ref().unwrap().contours().len(),2); assert_eq!(rows[0].fill_rule,"nonzero");
}
#[cfg(feature="wire")]
#[test]
fn buckle_archive_reopen_and_png_preserve_hole() {
    use flush_export::{raster_scene, DrawRow, PathRow};
    let (p,c,e)=fixture(); let edited=recolor(p,c,e);
    struct Temp(std::path::PathBuf);
    impl Drop for Temp {fn drop(&mut self){let _=std::fs::remove_dir_all(&self.0);}}
    let dir=std::env::temp_dir().join(format!("loosh-v04-{}-{}",std::process::id(),std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()));
    std::fs::create_dir(&dir).unwrap(); let _guard=Temp(dir.clone());
    let file=dir.join("hebilla.flush"); let fingerprint=flush_io::archive::save(&file,&edited,None).unwrap();
    let (reopened,actual)=flush_io::archive::load(&file).unwrap(); assert_eq!(fingerprint,actual); assert_eq!(reopened,edited);
    let s=Session::new(1,reopened).unwrap();
    let Data::Geometry{mut rows}=s.query(1,Query::Geometry{composition:c},Access{read_document:true,edit_document:false,context:Context::Project}).unwrap().data else {panic!("expected geometry")};
    assert_eq!(rows.len(),1); let row=rows.pop().unwrap(); assert_eq!(row.id,e);
    let rgba=raster_scene(64,64,&[DrawRow::Path(PathRow{path:row.topology.unwrap(),matrix:row.matrix,fill:row.appearance.fill,stroke:row.appearance.stroke,profile:row.width_profile,opacity:row.appearance.opacity,blend:row.appearance.blend_mode})]).unwrap();
    let pixel=|x:usize,y:usize| &rgba[(y*64+x)*4..(y*64+x+1)*4];
    assert_eq!(pixel(12,12),[0,128,255,255]); assert_eq!(pixel(32,32),[0,0,0,0]); assert_eq!(pixel(2,2),[0,0,0,0]);
    let out=dir.join("frames"); flush_engine::export::export_saved(&file,&out,0,0).unwrap();
    let png=std::fs::read(out.join("frame-000000.png")).unwrap(); assert_eq!(&png[..8],b"\x89PNG\r\n\x1a\n");
    assert_eq!(u32::from_be_bytes(png[16..20].try_into().unwrap()),64); assert_eq!(u32::from_be_bytes(png[20..24].try_into().unwrap()),64);
    assert!(out.join("COMPLETE").is_file()); assert_eq!(flush_io::archive::load(&file).unwrap().1,fingerprint);
}
