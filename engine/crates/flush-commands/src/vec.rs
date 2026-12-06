use flush_document::{Project,Appearance,ComponentMap,EntityKind,DocumentError};
use flush_geometry::Rectangle;
use flush_types::{CompositionId,LayerId,Vec2};
use crate::{CommandError,transaction::{Patch,MAX_PATCHES}};
pub(crate) fn create(p:&mut Project,patches:&mut Vec<Patch>,composition:CompositionId,layer:LayerId,origin:Vec2,rectangle:Rectangle,appearance:Appearance)->Result<(),CommandError>{
 if patches.len()>=MAX_PATCHES{return Err(CommandError::BudgetExceeded);}if !origin.is_finite()||!rectangle.valid()||!appearance.valid(){return Err(CommandError::InvalidPayload);}
 let c=p.composition(composition)?;if c.entities.values().filter(|e|e.components.rectangle.is_some()||e.components.vector_path.is_some()).count()>=2048{return Err(CommandError::BudgetExceeded);}let l=c.layers.get(&layer).ok_or(DocumentError::MissingLayer)?;if l.parent_layer.is_some(){return Err(CommandError::Unsupported);}if !l.visible{return Err(CommandError::InvalidPayload);}let index=l.ordered_root_entities.len();
 let id=p.create_entity(composition,layer,"Rectangle".into(),EntityKind::Object,ComponentMap{transform:flush_math::Transform{position:origin,..Default::default()},appearance:Some(appearance),rectangle:Some(rectangle),..Default::default()})?;
 patches.push(Patch::InsertRoot{composition,entity:p.entity(composition,id)?.clone(),index});Ok(())
}

/// Scene-space anchors with absolute incoming/outgoing control points.
#[derive(Debug,Clone,Copy,PartialEq)]
pub struct PenAnchor {pub position:Vec2,pub incoming:Vec2,pub outgoing:Vec2}
pub(crate) fn create_path(p:&mut Project,patches:&mut Vec<Patch>,composition:CompositionId,layer:LayerId,anchors:&[PenAnchor],closed:bool,appearance:Appearance)->Result<(),CommandError>{
 use flush_geometry::{VectorPath,Contour,Vertex,CubicSegment,WindingRule};
 use flush_types::{GeometryId,VertexId,SegmentId,Paint};
 let n=anchors.len();if anchors.iter().any(|a|[a.position,a.incoming,a.outgoing].iter().any(|p|!p.is_finite()||p.x.abs()>1e9||p.y.abs()>1e9)){return Err(CommandError::InvalidPayload)}
 if !(2..=1024).contains(&n)||(closed&&n<3)||!appearance.valid()||(!closed&&appearance.fill!=Paint::None)|| (appearance.fill==Paint::None&&(appearance.stroke.paint==Paint::None||appearance.stroke.width<=0.)){return Err(CommandError::InvalidPayload);}
 if patches.len()>=MAX_PATCHES{return Err(CommandError::BudgetExceeded)}
 let c=p.composition(composition)?;let l=c.layers.get(&layer).ok_or(DocumentError::MissingLayer)?;
 if l.parent_layer.is_some()||!l.visible||l.locked{return Err(CommandError::InvalidPayload)}
 if c.entities.values().filter(|e|e.components.rectangle.is_some()||e.components.vector_path.is_some()).count()>=2048{return Err(CommandError::BudgetExceeded)}
 let index=l.ordered_root_entities.len();let m=if closed{n}else{n-1};
 let existing:usize=c.entities.values().filter_map(|e|e.components.vector_path.as_ref()).flat_map(|p|p.contours()).map(|c|c.segments.len()).sum();if existing.saturating_add(m)>8192{return Err(CommandError::BudgetExceeded)}
 let origin=anchors[0].position;let local=|v:Vec2|Vec2::new(v.x-origin.x,v.y-origin.y);
 let base=p.reserve_geometry_ids((1+n+m) as u128)?;let bad=|_|CommandError::InvalidPayload;
 let vertices=anchors.iter().enumerate().map(|(i,a)|Ok(Vertex{id:VertexId::from_u128(base+1+i as u128).map_err(bad)?,position:local(a.position)})).collect::<Result<Vec<_>,CommandError>>()?;
 let segments=(0..m).map(|i|{let j=(i+1)%n;Ok(CubicSegment{id:SegmentId::from_u128(base+1+n as u128+i as u128).map_err(bad)?,from:vertices[i].id,to:vertices[j].id,control1:local(anchors[i].outgoing),control2:local(anchors[j].incoming)})}).collect::<Result<Vec<_>,CommandError>>()?;
 let path=VectorPath::new(GeometryId::from_u128(base).map_err(bad)?,WindingRule::NonZero,vec![Contour{closed,vertices,segments}]).map_err(|_|CommandError::InvalidPayload)?;
 let id=p.create_entity(composition,layer,"Path".into(),EntityKind::Object,ComponentMap{transform:flush_math::Transform{position:origin,..Default::default()},appearance:Some(appearance),vector_path:Some(path),..Default::default()})?;
 patches.push(Patch::InsertRoot{composition,entity:p.entity(composition,id)?.clone(),index});Ok(())
}

/// Edit authored local geometry. Staging owns the allocator and discards it on error.
pub(crate) fn edit_path(p:&mut Project,patches:&mut Vec<Patch>,edit:&crate::transaction::Edit)->Result<(),CommandError>{
 use crate::transaction::Edit;
 use flush_types::{VertexId,SegmentId};
 let (composition,entity)=match edit{Edit::SplitPath{composition,entity,..}|Edit::MoveVertex{composition,entity,..}|Edit::MoveTangent{composition,entity,..}=>(*composition,*entity),_=>return Err(CommandError::Unsupported)};
 if patches.len()>=MAX_PATCHES{return Err(CommandError::BudgetExceeded)}
 let c=p.composition(composition)?;flush_document::hierarchy::editable(c,entity)?;
 let before=p.entity(composition,entity)?.clone();let mut after=before.clone();
 if after.components.primitive.is_some()||!after.components.width_profile.is_empty(){return Err(CommandError::InvalidPayload)}
 let path=after.components.vector_path.as_mut().ok_or(CommandError::InvalidPayload)?;
 let bad=|_:flush_geometry::PathError|CommandError::InvalidPayload;
 match edit{
  Edit::MoveVertex{vertex,position,..}=>path.move_vertex(*vertex,*position).map_err(bad)?,
  Edit::MoveTangent{vertex,outgoing,position,smooth,..}=>{
   let contour=path.contours().iter().find(|c|c.vertices.iter().any(|v|v.id==*vertex)).ok_or(CommandError::InvalidPayload)?;
   let anchor=contour.vertices.iter().find(|v|v.id==*vertex).ok_or(CommandError::InvalidPayload)?.position;
   let incoming=contour.segments.iter().find(|s|s.to==*vertex).copied();let out=contour.segments.iter().find(|s|s.from==*vertex).copied();
   let mirror=Vec2::new(2.*anchor.x-position.x,2.*anchor.y-position.y);
   if *outgoing{let s=out.ok_or(CommandError::InvalidPayload)?;path.set_controls(s.id,*position,s.control2).map_err(bad)?;if *smooth{if let Some(s)=incoming{path.set_controls(s.id,s.control1,mirror).map_err(bad)?;}}}
   else{let s=incoming.ok_or(CommandError::InvalidPayload)?;path.set_controls(s.id,s.control1,*position).map_err(bad)?;if *smooth{if let Some(s)=out{path.set_controls(s.id,mirror,s.control2).map_err(bad)?;}}}
  },
  Edit::SplitPath{segment,t,..}=>{let count:usize=c.entities.values().filter_map(|e|e.components.vector_path.as_ref()).flat_map(|p|p.contours()).map(|c|c.segments.len()).sum();if count>=8192{return Err(CommandError::BudgetExceeded)}let base=p.reserve_geometry_ids(2)?;path.split_segment(*segment,*t,VertexId::from_u128(base).map_err(|_|CommandError::InvalidPayload)?,SegmentId::from_u128(base+1).map_err(|_|CommandError::InvalidPayload)?).map_err(bad)?;},
  _=>return Err(CommandError::Unsupported),
 }
 if before==after{return Ok(())}let mut snapshot=p.snapshot();snapshot.compositions.get_mut(&composition).ok_or(DocumentError::MissingComposition)?.entities.insert(entity,after.clone());*p=Project::from_snapshot(snapshot)?;
 patches.push(Patch::Hierarchy{composition,entities:vec![(entity,Some(before),Some(after))],layers:vec![]});Ok(())
}

/// Create a parametric entity with a validated derived cubic cache.
pub(crate) fn create_primitive(p:&mut Project,patches:&mut Vec<Patch>,composition:CompositionId,layer:LayerId,origin:Vec2,primitive:flush_geometry::ParametricShape,appearance:Appearance)->Result<(),CommandError>{
 use flush_types::Paint;
 if !origin.is_finite()||origin.x.abs()>1e9||origin.y.abs()>1e9||!primitive.valid()||!appearance.valid()||(!primitive.closed()&&appearance.fill!=Paint::None)||(appearance.fill==Paint::None&&(appearance.stroke.paint==Paint::None||appearance.stroke.width<=0.)){return Err(CommandError::InvalidPayload)}
 if patches.len()>=MAX_PATCHES{return Err(CommandError::BudgetExceeded)}
 let c=p.composition(composition)?;let l=c.layers.get(&layer).ok_or(DocumentError::MissingLayer)?;
 if l.parent_layer.is_some()||!l.visible||l.locked{return Err(CommandError::InvalidPayload)}
 if c.entities.values().filter(|e|e.components.rectangle.is_some()||e.components.vector_path.is_some()).count()>=2048{return Err(CommandError::BudgetExceeded)}
 let index=l.ordered_root_entities.len();let m=primitive.curves().map_err(|_|CommandError::InvalidPayload)?.len();let existing:usize=c.entities.values().filter_map(|e|e.components.vector_path.as_ref()).flat_map(|p|p.contours()).map(|c|c.segments.len()).sum();if existing.saturating_add(m)>8192{return Err(CommandError::BudgetExceeded)}
 let base=p.reserve_geometry_ids(primitive.id_count().map_err(|_|CommandError::InvalidPayload)?)?;let path=primitive.to_path(base).map_err(|_|CommandError::InvalidPayload)?;
 let id=p.create_entity(composition,layer,primitive.name().into(),EntityKind::Object,ComponentMap{transform:flush_math::Transform{position:origin,..Default::default()},appearance:Some(appearance),vector_path:Some(path),primitive:Some(primitive),..Default::default()})?;
 patches.push(Patch::InsertRoot{composition,entity:p.entity(composition,id)?.clone(),index});Ok(())
}
/// Explicit conversion: keep the same geometry and all its IDs. Undo restores parameters.
pub(crate) fn convert_primitive(p:&mut Project,patches:&mut Vec<Patch>,composition:CompositionId,entity:flush_types::EntityId)->Result<(),CommandError>{
 if patches.len()>=MAX_PATCHES{return Err(CommandError::BudgetExceeded)}
 flush_document::hierarchy::editable(p.composition(composition)?,entity)?;
 let before=p.entity(composition,entity)?.clone();let mut after=before.clone();if after.components.primitive.take().is_none(){return Err(CommandError::InvalidPayload)}
 let mut snapshot=p.snapshot();snapshot.compositions.get_mut(&composition).ok_or(DocumentError::MissingComposition)?.entities.insert(entity,after.clone());*p=Project::from_snapshot(snapshot)?;
 patches.push(Patch::Hierarchy{composition,entities:vec![(entity,Some(before),Some(after))],layers:vec![]});Ok(())
}

/// Experimental detached face fill. Source paths remain authored and unchanged.
/// Only visible, stroke-only root vector paths in the active drawing layer
/// participate. No gap closing, animated scenes or cross-layer inference.
pub(crate) fn fill_region(p:&mut Project,patches:&mut Vec<Patch>,composition:CompositionId,layer:LayerId,point:Vec2,fill:flush_types::Paint,gap_tolerance:f64)->Result<(),CommandError>{
 use flush_geometry::{VectorPath,Contour,Vertex,CubicSegment,WindingRule,RegionOptions,RegionLocation,build_regions};
 use flush_types::{Paint,GeometryId,VertexId,SegmentId};
 if !point.is_finite()||!matches!(fill,Paint::Solid(c) if c.is_valid() && c.a>0.)||gap_tolerance!=0. {return Err(CommandError::InvalidPayload)}
 if patches.len()>=MAX_PATCHES{return Err(CommandError::BudgetExceeded)}
 let c=p.composition(composition)?;
 if !c.tracks.is_empty(){return Err(CommandError::Unsupported)}
 if point.x<0.||point.y<0.||point.x>c.settings.width as f64||point.y>c.settings.height as f64{return Err(CommandError::InvalidPayload)}
 let l=c.layers.get(&layer).ok_or(DocumentError::MissingLayer)?;
 if l.parent_layer.is_some()||!l.visible||l.locked||l.kind!=flush_document::LayerKind::Drawing||(c.layers.values().any(|v|v.solo)&&!l.solo){return Err(CommandError::InvalidPayload)}
 if c.entities.values().filter(|e|e.components.rectangle.is_some()||e.components.vector_path.is_some()).count()>=2048{return Err(CommandError::BudgetExceeded)}
 let mut paths=Vec::new();let mut first=None;let mut input_segments=0usize;
 for (index,id) in l.ordered_root_entities.iter().enumerate(){
  let e=p.entity(composition,*id)?;
  let Some(a)=e.components.appearance else{continue};
  if !a.visible||a.opacity<=0.||a.fill!=Paint::None||a.stroke.width<=0.||!matches!(a.stroke.paint,Paint::Solid(color) if color.a>0.){continue}
  let Some(path)=e.components.vector_path.as_ref() else{continue};
  let m=flush_document::hierarchy::world(c,*id)?;
  let map=|v|m.transform_point(v).map_err(|_|CommandError::InvalidPayload);
  let mut contours=path.contours().to_vec();
  for contour in &mut contours{
   input_segments=input_segments.saturating_add(contour.segments.len());if input_segments>1024{return Err(CommandError::BudgetExceeded)}
   for v in &mut contour.vertices{v.position=map(v.position)?;}
   for s in &mut contour.segments{s.control1=map(s.control1)?;s.control2=map(s.control2)?;}
  }
  paths.push(VectorPath::new(path.id(),path.winding(),contours).map_err(|_|CommandError::InvalidPayload)?);first.get_or_insert(index);
 }
 let Some(index)=first else{return Ok(())};
 let refs=paths.iter().collect::<Vec<_>>();
 let arrangement=build_regions(&refs,RegionOptions::default()).map_err(|e|match e{flush_geometry::RegionError::BudgetExceeded=>CommandError::BudgetExceeded,_=>CommandError::InvalidPayload})?;
 let RegionLocation::Face(face)=arrangement.locate(point).map_err(|_|CommandError::InvalidPayload)? else{return Ok(())};
 let f=&arrangement.faces()[face];let rings=std::iter::once(&f.outer).chain(f.holes.iter()).collect::<Vec<_>>();
 let count=rings.iter().map(|r|r.len()).sum::<usize>();
 let existing:usize=c.entities.values().filter_map(|e|e.components.vector_path.as_ref()).flat_map(|p|p.contours()).map(|c|c.segments.len()).sum();
 if count>1024||existing.saturating_add(count)>8192{return Err(CommandError::BudgetExceeded)}
 let base=p.reserve_geometry_ids((1+2*count) as u128)?;let mut next=base;
 let bad=|_|CommandError::InvalidPayload;
 let mut contours=Vec::new();
 for ring in rings{
  if ring.len()<3{return Err(CommandError::InvalidPayload)}
  let mut vertices=Vec::new();for &v in ring{next+=1;vertices.push(Vertex{id:VertexId::from_u128(next).map_err(bad)?,position:arrangement.vertices()[v]});}
  let mut segments=Vec::new();for i in 0..vertices.len(){next+=1;segments.push(CubicSegment::line(SegmentId::from_u128(next).map_err(bad)?,vertices[i],vertices[(i+1)%vertices.len()]));}
  contours.push(Contour{closed:true,vertices,segments});
 }
 let path=VectorPath::new(GeometryId::from_u128(base).map_err(bad)?,WindingRule::NonZero,contours).map_err(|_|CommandError::InvalidPayload)?;
 let id=p.create_entity(composition,layer,"Region Fill".into(),EntityKind::Object,ComponentMap{appearance:Some(Appearance{fill,..Default::default()}),vector_path:Some(path),..Default::default()})?;
 // Insert beneath the first source stroke, above prior fills at that position.
 let mut snapshot=p.snapshot();let order=&mut snapshot.compositions.get_mut(&composition).ok_or(DocumentError::MissingComposition)?.layers.get_mut(&layer).ok_or(DocumentError::MissingLayer)?.ordered_root_entities;
 if order.pop()!=Some(id){return Err(CommandError::InvalidPayload)}order.insert(index,id);*p=Project::from_snapshot(snapshot)?;
 patches.push(Patch::InsertRoot{composition,entity:p.entity(composition,id)?.clone(),index});Ok(())
}

/// Experimental straight knife: cut one open stroke at a single interior
/// transverse candidate. Both resulting contours retain the entity and style.
/// No flattening or snapping of the authored cubic; no closed-shape cutting.
pub(crate) fn knife_cut(p:&mut Project,patches:&mut Vec<Patch>,composition:CompositionId,entity:flush_types::EntityId,start:Vec2,end:Vec2)->Result<(),CommandError>{
 use flush_geometry::{CubicBezier,VectorPath,Contour,IntersectionOptions,CurveContacts,ContactKind,intersect_cubics};
 use flush_types::{Paint,VertexId,SegmentId};
 let bad=|_:flush_geometry::PathError|CommandError::InvalidPayload;
 if patches.len()>=MAX_PATCHES{return Err(CommandError::BudgetExceeded)}
 if !start.is_finite()||!end.is_finite()||(end.x-start.x).hypot(end.y-start.y)<1e-6{return Err(CommandError::InvalidPayload)}
 let c=p.composition(composition)?;if !c.tracks.is_empty(){return Err(CommandError::Unsupported)}
 flush_document::hierarchy::editable(c,entity)?;
 let before=p.entity(composition,entity)?.clone();let mut after=before.clone();
 let a=before.components.appearance.ok_or(CommandError::InvalidPayload)?;
 if !a.visible||a.opacity<=0.||a.fill!=Paint::None||a.stroke.width<=0.||!matches!(a.stroke.paint,Paint::Solid(color) if color.a>0.)||before.components.primitive.is_some()||!before.components.width_profile.is_empty(){return Err(CommandError::Unsupported)}
 let layer=c.layers.get(&before.layer_id).ok_or(DocumentError::MissingLayer)?;
 if !layer.ordered_root_entities.contains(&entity)||!layer.visible||layer.locked||layer.parent_layer.is_some()||layer.kind!=flush_document::LayerKind::Drawing||(c.layers.values().any(|v|v.solo)&&!layer.solo){return Err(CommandError::Unsupported)}
 let path=before.components.vector_path.as_ref().ok_or(CommandError::InvalidPayload)?;
 if path.contours().iter().any(|v|v.closed){return Err(CommandError::Unsupported)}
 let total=path.contours().iter().map(|v|v.segments.len()).sum::<usize>();if total>128{return Err(CommandError::BudgetExceeded)}
 let world=flush_document::hierarchy::world(c,entity)?;
 let mix=|t:f64|Vec2::new(start.x+(end.x-start.x)*t,start.y+(end.y-start.y)*t);
 let blade=CubicBezier::new([start,mix(1./3.),mix(2./3.),end]).map_err(bad)?;
 let opts=IntersectionOptions{max_visits:8192,..Default::default()};let mut hit=None;
 for (ci,contour) in path.contours().iter().enumerate(){for (si,s) in contour.segments.iter().enumerate(){
  let local=path.curve(s.id).map_err(bad)?.points();let mut pts=local;
  for v in &mut pts{*v=world.transform_point(*v).map_err(|_|CommandError::InvalidPayload)?;}
  let curve=CubicBezier::new(pts).map_err(bad)?;
  let contacts=intersect_cubics(curve,blade,opts).map_err(|e|match e{flush_geometry::IntersectionError::BudgetExceeded=>CommandError::BudgetExceeded,_=>CommandError::InvalidPayload})?;
  let CurveContacts::Candidates(contacts)=contacts else{return Err(CommandError::Unsupported)};
  for h in contacts{if !h.within_tolerance||h.kind!=ContactKind::TransverseCandidate||h.t<=1e-5||h.t>=1.-1e-5||h.u<=1e-5||h.u>=1.-1e-5||hit.is_some(){return Err(CommandError::Unsupported)}hit=Some((ci,si,s.id,h.t));}
 }}
 let Some((ci,si,segment,t))=hit else{return Ok(())};
 let count:usize=c.entities.values().filter_map(|e|e.components.vector_path.as_ref()).flat_map(|p|p.contours()).map(|v|v.segments.len()).sum();if count>=8192{return Err(CommandError::BudgetExceeded)}
 let base=p.reserve_geometry_ids(3)?;
 let first=VertexId::from_u128(base).map_err(|_|CommandError::InvalidPayload)?;let second=VertexId::from_u128(base+1).map_err(|_|CommandError::InvalidPayload)?;let new_seg=SegmentId::from_u128(base+2).map_err(|_|CommandError::InvalidPayload)?;
 let mut split=path.clone();split.split_segment(segment,t,first,new_seg).map_err(bad)?;
 let mut contours=split.contours().to_vec();let original=contours.remove(ci);let mid=si+1;
 let left=Contour{closed:false,vertices:original.vertices[..=mid].to_vec(),segments:original.segments[..mid].to_vec()};
 let mut right=Contour{closed:false,vertices:original.vertices[mid..].to_vec(),segments:original.segments[mid..].to_vec()};
 right.vertices[0].id=second;right.segments[0].from=second;
 contours.insert(ci,left);contours.insert(ci+1,right);
 after.components.vector_path=Some(VectorPath::new(path.id(),path.winding(),contours).map_err(bad)?);
 let mut snapshot=p.snapshot();snapshot.compositions.get_mut(&composition).ok_or(DocumentError::MissingComposition)?.entities.insert(entity,after.clone());*p=Project::from_snapshot(snapshot)?;
 patches.push(Patch::Hierarchy{composition,entities:vec![(entity,Some(before),Some(after))],layers:vec![]});Ok(())
}

/// Single scene-space disk stamp on one authored open stroke. Keeps exact
/// cubic subcurves; conservative boundary approximation, not outline clipping.
pub(crate) fn erase_disk(p:&mut Project,patches:&mut Vec<Patch>,composition:CompositionId,entity:flush_types::EntityId,center:Vec2,radius:f64)->Result<(),CommandError>{
 use flush_geometry::{CubicBezier,VectorPath,Contour,Vertex,CubicSegment,outside_disk_ranges,PathError};
 use flush_types::{Paint,VertexId,SegmentId};
 let bad=|e:PathError|if matches!(e,PathError::ComplexityLimit|PathError::PrecisionLimit){CommandError::BudgetExceeded}else{CommandError::InvalidPayload};
 if patches.len()>=MAX_PATCHES{return Err(CommandError::BudgetExceeded)}
 if !center.is_finite()||center.x.abs()>1e9||center.y.abs()>1e9||!radius.is_finite()||!(0.5..=250.).contains(&radius){return Err(CommandError::InvalidPayload)}
 let c=p.composition(composition)?;if !c.tracks.is_empty(){return Err(CommandError::Unsupported)}
 flush_document::hierarchy::editable(c,entity)?;
 let before=p.entity(composition,entity)?.clone();let mut after=before.clone();let a=before.components.appearance.ok_or(CommandError::InvalidPayload)?;
 if !a.visible||a.opacity<=0.||a.fill!=Paint::None||a.stroke.width<=0.||!matches!(a.stroke.paint,Paint::Solid(color) if color.a>0.)||before.components.primitive.is_some()||!before.components.width_profile.is_empty()||before.kind!=EntityKind::Object||!before.ordered_children.is_empty()||!before.components.extensions.is_empty()||!before.components.asset_refs.is_empty(){return Err(CommandError::Unsupported)}
 let layer=c.layers.get(&before.layer_id).ok_or(DocumentError::MissingLayer)?.clone();
 if !layer.ordered_root_entities.contains(&entity)||!layer.visible||layer.locked||layer.parent_layer.is_some()||layer.kind!=flush_document::LayerKind::Drawing||(c.layers.values().any(|v|v.solo)&&!layer.solo){return Err(CommandError::Unsupported)}
 let path=before.components.vector_path.as_ref().ok_or(CommandError::InvalidPayload)?;
 if path.contours().iter().any(|v|v.closed){return Err(CommandError::Unsupported)}
 let total=path.contours().iter().map(|v|v.segments.len()).sum::<usize>();if total>128{return Err(CommandError::BudgetExceeded)}
 let count:usize=c.entities.values().filter_map(|e|e.components.vector_path.as_ref()).flat_map(|p|p.contours()).map(|v|v.segments.len()).sum();
 let world=flush_document::hierarchy::world(c,entity)?;
 let mut visits=0;let mut changed=false;let mut plans=Vec::new();let mut piece_count=0usize;
 for contour in path.contours(){let mut plan=Vec::new();for s in &contour.segments{
   let local=path.curve(s.id).map_err(bad)?;let mut pts=local.points();for v in &mut pts{*v=world.transform_point(*v).map_err(|_|CommandError::InvalidPayload)?;}
   let ranges=outside_disk_ranges(CubicBezier::new(pts).map_err(bad)?,center,radius,&mut visits).map_err(bad)?;
   changed|=ranges.len()!=1||ranges.first()!=Some(&(0.,1.));piece_count+=ranges.len();plan.push((local,ranges));
 }plans.push(plan);}
 if !changed{return Ok(())}if piece_count>256||count-total+piece_count>8192{return Err(CommandError::BudgetExceeded)}
 let mut contours=Vec::new();
 for (source,plan) in path.contours().iter().zip(plans){
  let mut current=Contour{closed:false,vertices:vec![],segments:vec![]};
  let flush=|current:&mut Contour,out:&mut Vec<Contour>|{if !current.segments.is_empty(){out.push(std::mem::replace(current,Contour{closed:false,vertices:vec![],segments:vec![]}));}};
  for (i,(curve,ranges)) in plan.into_iter().enumerate(){
   if ranges.is_empty(){flush(&mut current,&mut contours);continue}
   for (j,(lo,hi)) in ranges.iter().copied().enumerate(){
    if lo>0.{flush(&mut current,&mut contours);}
    let left=if hi<1.{curve.split(hi).map_err(bad)?.0}else{curve};let piece=if lo>0.{left.split(lo/hi).map_err(bad)?.1}else{left};let pts=piece.points();
    if current.vertices.is_empty(){let v=if lo==0.{source.vertices[i]}else{Vertex{id:VertexId::from_u128(p.reserve_geometry_ids(1)?).map_err(|_|CommandError::InvalidPayload)?,position:pts[0]}};current.vertices.push(v);}
    let from=current.vertices.last().ok_or(CommandError::InvalidPayload)?.id;
    let end=if hi==1.{source.vertices[i+1]}else{Vertex{id:VertexId::from_u128(p.reserve_geometry_ids(1)?).map_err(|_|CommandError::InvalidPayload)?,position:pts[3]}};
    let id=if j==0{source.segments[i].id}else{SegmentId::from_u128(p.reserve_geometry_ids(1)?).map_err(|_|CommandError::InvalidPayload)?};
    current.vertices.push(end);current.segments.push(CubicSegment{id,from,to:end.id,control1:pts[1],control2:pts[2]});
    if hi<1.{flush(&mut current,&mut contours);}
   }
  }flush(&mut current,&mut contours);
 }
 let mut snapshot=p.snapshot();let comp=snapshot.compositions.get_mut(&composition).ok_or(DocumentError::MissingComposition)?;
 if contours.is_empty(){
  let mut next_layer=layer.clone();next_layer.ordered_root_entities.retain(|id|*id!=entity);comp.entities.remove(&entity);comp.layers.insert(layer.id,next_layer.clone());*p=Project::from_snapshot(snapshot)?;
  patches.push(Patch::Hierarchy{composition,entities:vec![(entity,Some(before),None)],layers:vec![(layer.id,Some(layer),Some(next_layer))]});
 }else{
  after.components.vector_path=Some(VectorPath::new(path.id(),path.winding(),contours).map_err(bad)?);comp.entities.insert(entity,after.clone());*p=Project::from_snapshot(snapshot)?;
  patches.push(Patch::Hierarchy{composition,entities:vec![(entity,Some(before),Some(after))],layers:vec![]});
 }
 Ok(())
}
