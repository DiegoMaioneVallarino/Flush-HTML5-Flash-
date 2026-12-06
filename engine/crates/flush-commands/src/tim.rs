//! TIM-013 property-track subset. Exposure tracks are V05.
use crate::{CommandError,transaction::Patch};
use flush_animation::{Channel,Track};
use flush_document::{Project,DocumentError};
use flush_types::{CompositionId,EntityId,TrackId};
/// Apply only validated detached snapshots; high-water mark is never rewound by history.
pub(crate) fn replace(p:&mut Project,patches:&mut Vec<Patch>,composition:CompositionId,id:TrackId,before:Option<Track>,after:Option<Track>)->Result<(),CommandError>{
 if before==after{return Ok(())}
 let count=|t:&Option<Track>|t.as_ref().map_or(0,|t|t.keys.len());
 let stored:usize=patches.iter().map(|p|match p{Patch::Track{before,after,..}=>count(before)+count(after),_=>0}).sum();
 if stored+count(&before)+count(&after)>8192{return Err(CommandError::BudgetExceeded)}if patches.len()>=crate::transaction::MAX_PATCHES{return Err(CommandError::BudgetExceeded)}
 let mut s=p.snapshot();let c=s.compositions.get_mut(&composition).ok_or(DocumentError::MissingComposition)?;if c.tracks.get(&id)!=before.as_ref(){return Err(CommandError::InvalidPayload)}
 if let Some(t)=after.as_ref(){c.tracks.insert(id,t.clone());}else{c.tracks.remove(&id);}
 *p=Project::from_snapshot(s)?;patches.push(Patch::Track{composition,id,before,after});Ok(())
}
pub(crate) fn create(p:&mut Project,patches:&mut Vec<Patch>,composition:CompositionId,entity:EntityId,channel:Channel)->Result<(),CommandError>{
 let c=p.composition(composition)?;flush_document::hierarchy::editable(c,entity)?;
 if c.tracks.values().any(|t|t.entity==entity&&t.channel==channel){return Err(CommandError::InvalidPayload)}
 if c.tracks.len()>=flush_animation::MAX_TRACKS_PER_SCENE{return Err(CommandError::BudgetExceeded)}
 let id=TrackId::from_u128(p.reserve_animation_id()?).map_err(|_|CommandError::InvalidPayload)?;
 replace(p,patches,composition,id,None,Some(Track{id,entity,channel,keys:vec![]}))
}
pub(crate) fn get(p:&Project,composition:CompositionId,id:TrackId)->Result<Track,CommandError>{let c=p.composition(composition)?;let t=c.tracks.get(&id).ok_or(CommandError::InvalidPayload)?;flush_document::hierarchy::editable(c,t.entity)?;Ok(t.clone())}
pub(crate) fn remove(p:&mut Project,patches:&mut Vec<Patch>,composition:CompositionId,id:TrackId)->Result<(),CommandError>{let t=get(p,composition,id)?;replace(p,patches,composition,id,Some(t),None)}
