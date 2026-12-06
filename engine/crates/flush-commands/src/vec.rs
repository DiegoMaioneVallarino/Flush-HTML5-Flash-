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
 if after.components.primitive.is_some(){return Err(CommandError::InvalidPayload)}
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
