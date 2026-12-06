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
