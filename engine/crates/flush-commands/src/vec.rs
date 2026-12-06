use flush_document::{Project,Appearance,ComponentMap,EntityKind,DocumentError};
use flush_geometry::Rectangle;
use flush_types::{CompositionId,LayerId,Vec2};
use crate::{CommandError,transaction::{Patch,MAX_PATCHES}};
pub(crate) fn create(p:&mut Project,patches:&mut Vec<Patch>,composition:CompositionId,layer:LayerId,origin:Vec2,rectangle:Rectangle,appearance:Appearance)->Result<(),CommandError>{
 if patches.len()>=MAX_PATCHES{return Err(CommandError::BudgetExceeded);}if !origin.is_finite()||!rectangle.valid()||!appearance.valid(){return Err(CommandError::InvalidPayload);}
 let c=p.composition(composition)?;if c.entities.values().filter(|e|e.components.rectangle.is_some()).count()>=2048{return Err(CommandError::BudgetExceeded);}let l=c.layers.get(&layer).ok_or(DocumentError::MissingLayer)?;if l.parent_layer.is_some(){return Err(CommandError::Unsupported);}if !l.visible{return Err(CommandError::InvalidPayload);}let index=l.ordered_root_entities.len();
 let id=p.create_entity(composition,layer,"Rectangle".into(),EntityKind::Object,ComponentMap{transform:flush_math::Transform{position:origin,..Default::default()},appearance:Some(appearance),rectangle:Some(rectangle),..Default::default()})?;
 patches.push(Patch::InsertRoot{composition,entity:p.entity(composition,id)?.clone(),index});Ok(())
}
