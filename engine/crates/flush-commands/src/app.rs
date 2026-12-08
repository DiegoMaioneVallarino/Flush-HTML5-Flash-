use flush_document::{Project,DocumentError};
use flush_types::PropertyValue as V;
use crate::{CommandError,transaction::{Edit,Patch,Invalidation,targets,property}};
pub(crate) fn appearance(p:&mut Project,patches:&mut Vec<Patch>,edit:&Edit)->Result<(),CommandError>{
    let (addresses,key,after,invalidation)=match edit {
        Edit::Fill{targets,fill}=>(targets,"appearance.fill",V::Paint(*fill),Invalidation::Material),
        Edit::Stroke{targets,stroke}=>(targets,"appearance.stroke",V::Stroke(*stroke),Invalidation::GeometryMaterial),
        Edit::Opacity{targets,opacity}=>(targets,"appearance.opacity",V::Scalar(*opacity),Invalidation::Composition),
        Edit::Blending{targets,mode}=>(targets,"appearance.blendMode",V::BlendMode(*mode),Invalidation::Composition),
        _=>return Err(CommandError::Unsupported),
    };
    for (c,e) in targets(p,addresses)? {
        let a=p.entity(c,e)?.components.appearance.ok_or(DocumentError::InvalidComponent)?;
        let before=match key {"appearance.fill"=>V::Paint(a.fill),"appearance.stroke"=>V::Stroke(a.stroke),"appearance.opacity"=>V::Scalar(a.opacity),_=>V::BlendMode(a.blend_mode)};
        property(p,patches,c,e,key,before,after.clone(),invalidation)?;
    }Ok(())
}

pub(crate) fn width_profile(p:&mut Project,patches:&mut Vec<Patch>,target:&flush_types::EntityAddress,profile:&[flush_geometry::WidthSample])->Result<(),CommandError>{
    let (c,e)=targets(p,std::slice::from_ref(target))?[0];
    flush_document::hierarchy::editable(p.composition(c)?,e)?;
    let before=p.entity(c,e)?.clone();let mut after=before.clone();
    if profile.len()>64{return Err(CommandError::BudgetExceeded)}
    if before.components.vector_path.is_none()||before.components.primitive.is_some(){return Err(CommandError::Unsupported)}
    after.components.width_profile=profile.to_vec();after.components.validate()?;
    if before==after{return Ok(())}
    let mut s=p.snapshot();s.compositions.get_mut(&c).ok_or(DocumentError::MissingComposition)?.entities.insert(e,after.clone());*p=Project::from_snapshot(s)?;
    patches.push(Patch::Hierarchy{composition:c,entities:vec![(e,Some(before),Some(after))],layers:vec![]});Ok(())
}

/// Initial APP-004: fill only, same reversible property patch as APP-001.
pub(crate) fn gradient(p:&mut Project,patches:&mut Vec<Patch>,target:&flush_types::EntityAddress,channel:&str,gradient:flush_types::GradientSpec)->Result<(),CommandError>{
    if channel!="fill" {return Err(CommandError::Unsupported)}
    if !gradient.is_valid(){return Err(CommandError::InvalidPayload)}
    appearance(p,patches,&Edit::Fill{targets:vec![target.clone()],fill:flush_types::Paint::Gradient(gradient)})
}
