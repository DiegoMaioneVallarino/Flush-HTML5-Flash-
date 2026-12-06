//! ANI-001/002/003/004/007, initial single-key subset.
use crate::{CommandError,Edit,transaction::Patch,tim};
use flush_animation::{Keyframe,Interpolation};
use flush_document::Project;
use flush_types::KeyframeId;
pub(crate) fn apply(p:&mut Project,patches:&mut Vec<Patch>,edit:&Edit)->Result<(),CommandError>{
 let (c,id)=match edit{Edit::CreateKey{composition,track,..}|Edit::RemoveKey{composition,track,..}|Edit::MoveKey{composition,track,..}|Edit::KeyValue{composition,track,..}|Edit::KeyInterpolation{composition,track,..}=>(*composition,*track),_=>return Err(CommandError::Unsupported)};
 let before=tim::get(p,c,id)?;let mut after=before.clone();
 match edit{
 Edit::CreateKey{time,value,..}=>{let key=KeyframeId::from_u128(p.reserve_animation_id()?).map_err(|_|CommandError::InvalidPayload)?;after.insert(Keyframe{id:key,time:*time,value:*value,interpolation:Interpolation::Linear})},
 Edit::RemoveKey{key,..}=>after.remove(*key),
 Edit::MoveKey{key,time,..}=>after.edit(*key,Some(*time),None,None),
 Edit::KeyValue{key,value,..}=>after.edit(*key,None,Some(*value),None),
 Edit::KeyInterpolation{key,interpolation,..}=>after.edit(*key,None,None,Some(*interpolation)),
 _=>return Err(CommandError::Unsupported)
 }.map_err(|_|CommandError::InvalidPayload)?;
 tim::replace(p,patches,c,id,Some(before),Some(after))
}
