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

/// Apply an affine operation around a pivot in scene, parent or object-local coordinates.
/// Compute every result against the pre-edit pose, then record whole transforms (one patch per object).
pub(crate) fn transform(p:&mut Project,patches:&mut Vec<Patch>,edit:&crate::Edit)->Result<(),CommandError>{
    use crate::Edit;
    use flush_document::hierarchy;
    let (addresses,pivot,space,linear,preserve)=match edit {
        Edit::Rotate{targets,angle,pivot,space}=>(targets,*pivot,*space,Some(Affine2::rotation(*angle)?),true),
        Edit::Scale{targets,factors,pivot,space}=>(targets,*pivot,*space,Some(Affine2::scale(*factors)?),true),
        Edit::Skew{targets,angles,pivot,space}=>(targets,*pivot,*space,Some(Affine2::skew(*angles)?),true),
        Edit::Pivot{targets,pivot,space,preserve_appearance}=>(targets,*pivot,*space,None,*preserve_appearance),
        _=>return Err(CommandError::Unsupported),
    };
    if !pivot.is_finite(){return Err(CommandError::InvalidPayload)}
    if linear.is_none()&&space==Space::Parent{return Err(CommandError::Unsupported)}
    if let Some(m)=linear{m.inverse()?;}
    let items=targets(p,addresses)?;let selected:BTreeSet<_>=items.iter().copied().collect();let mut changes=vec![];
    for (c,id) in items {
        let comp=p.composition(c)?;hierarchy::editable(comp,id)?;let e=p.entity(c,id)?;let before=e.components.transform;
        let parent=parent_matrix(p,c,e.parent_id)?;let local=before.matrix()?;
        let mut ancestor=e.parent_id;let mut covered=false;while let Some(a)=ancestor{if selected.contains(&(c,a)){covered=true;break;}ancestor=p.entity(c,a)?.parent_id;}
        let after=if let Some(m)=linear {
            if covered||m==Affine2::IDENTITY{before}else{
                let delta=Affine2::translation(pivot)?.compose(m)?.compose(Affine2::translation(Vec2::new(-pivot.x,-pivot.y))?)?;
                let next=match space{Space::Scene=>parent.inverse()?.compose(delta)?.compose(parent)?.compose(local)?,Space::Parent=>delta.compose(local)?,Space::Local=>local.compose(delta)?};
                hierarchy::local_transform(before,next)?
            }
        }else{
            let q=match space{Space::Scene=>parent.compose(local)?.inverse()?.transform_point(pivot)?,Space::Local=>pivot,Space::Parent=>unreachable!()};
            if q==before.pivot{before}else if preserve{before.with_pivot_preserved(q)?}else{flush_math::Transform{pivot:q,..before}}
        };
        if before!=after{changes.push((c,id,before,after));}
    }
    if patches.len()+changes.len()>super::transaction::MAX_PATCHES{return Err(CommandError::BudgetExceeded)}
    for (composition,entity,before,after) in changes{p.set_transform(composition,entity,after)?;patches.push(Patch::Transform{composition,entity,before,after});}
    Ok(())
}
