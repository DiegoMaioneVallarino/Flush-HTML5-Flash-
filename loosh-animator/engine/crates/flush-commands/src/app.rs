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
