use std::collections::BTreeSet;
use flush_document::Project;
use flush_math::{Affine2,vector_add};
use flush_types::{EntityAddress,EntityId,CompositionId,Vec2,PropertyValue};
use crate::{CommandError,transaction::{Patch,Space,Invalidation,targets,property}};
fn parent_matrix(p:&Project,c:CompositionId,parent:Option<EntityId>)->Result<Affine2,CommandError>{
    let mut chain=vec![];let mut current=parent;
    while let Some(id)=current {let e=p.entity(c,id)?;chain.push(e.components.transform.matrix()?);current=e.parent_id;}
    let mut world=Affine2::IDENTITY;for m in chain.into_iter().rev(){world=world.compose(m)?;}Ok(world)
}
pub(crate) fn translate(p:&mut Project,patches:&mut Vec<Patch>,addresses:&[EntityAddress],delta:Vec2,space:Space)->Result<(),CommandError>{
    if !delta.is_finite(){return Err(CommandError::InvalidPayload);}
    let items=targets(p,addresses)?;let selected:BTreeSet<_>=items.iter().copied().collect();
    // Validate and compute against the same pre-edit pose. Selected descendants are
    // not moved again when their ancestor is also selected.
    let mut moves=vec![];
    for (c,id) in items {
        let e=p.entity(c,id)?;let mut parent=e.parent_id;let mut covered=false;
        while let Some(a)=parent {if selected.contains(&(c,a)){covered=true;break;}parent=p.entity(c,a)?.parent_id;}
        let before=e.components.transform.position;
        let after=if covered {before} else {let d=match space {
            Space::Parent=>delta,
            Space::Local=>e.components.transform.matrix()?.transform_vector(delta)?,
            Space::Scene=>parent_matrix(p,c,e.parent_id)?.inverse()?.transform_vector(delta)?,
        };vector_add(before,d)?};
        moves.push((c,id,before,after));
    }
    for (c,id,before,after) in moves {property(p,patches,c,id,"transform.position",PropertyValue::Vec2(before),PropertyValue::Vec2(after),Invalidation::WorldBounds)?;}Ok(())
}
