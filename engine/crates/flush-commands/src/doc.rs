use flush_document::{Project,SceneSettings};
use flush_types::{CompositionId,ProjectId};
use crate::{CommandError,transaction::{Patch,MAX_PATCHES}};
pub(crate) fn configure(p:&mut Project,patches:&mut Vec<Patch>,composition:CompositionId,after:SceneSettings)->Result<(),CommandError> {
    let before=p.composition(composition)?.settings;
    p.configure_scene(composition,after)?;
    if before!=after {if patches.len()>=MAX_PATCHES{return Err(CommandError::BudgetExceeded);}patches.push(Patch::Settings{composition,before,after});}Ok(())
}
pub(crate) fn validate(p:&Project,id:ProjectId)->Result<(),CommandError>{if p.id()!=id{return Err(CommandError::WrongProject);}p.validate()?;Ok(())}
