use crate::{CommandError,transaction::{Patch,replay,changes,ChangeSet}};
use flush_document::Project;
/// A bounded, in-memory linear history. Patches retain authored values and bounded changed hierarchy records;
/// no complete project snapshots retained here.
pub const MAX_HISTORY:usize=128;
#[derive(Debug,Clone)]
pub struct HistoryEntry { pub id:u64,pub label:String,pub command_ids:Vec<&'static str>,pub patch_count:usize,pub(crate) patches:Vec<Patch> }
#[derive(Debug,Default)]
pub(crate) struct History { entries:Vec<HistoryEntry>, cursor:usize }
impl History {
    pub fn entries(&self)->&[HistoryEntry]{&self.entries}
    pub fn cursor(&self)->usize{self.cursor}
    pub fn push(&mut self,entry:HistoryEntry){self.entries.truncate(self.cursor);self.entries.push(entry);if self.entries.len()>MAX_HISTORY{self.entries.remove(0);}self.cursor=self.entries.len();}
    pub fn undo_target(&self)->Result<usize,CommandError>{self.cursor.checked_sub(1).ok_or(CommandError::NothingToUndo)}
    pub fn redo_target(&self)->Result<usize,CommandError>{if self.cursor==self.entries.len(){Err(CommandError::NothingToRedo)}else{Ok(self.cursor+1)}}
    pub fn entry_target(&self,id:u64)->Result<usize,CommandError>{self.entries.iter().position(|e|e.id==id).map(|i|i+1).ok_or(CommandError::UnknownHistoryEntry)}
    pub fn stage(&self,p:&Project,target:usize)->Result<(Project,ChangeSet),CommandError>{
        let mut next=p.clone();let mut affected=ChangeSet::default();
        let mut apply=|entry:&HistoryEntry,forward|->Result<(),CommandError>{replay(&mut next,&entry.patches,forward)?;let c=changes(&entry.patches);affected.compositions.extend(c.compositions);affected.entities.extend(c.entities);affected.invalidations.extend(c.invalidations);Ok(())};
        if target<self.cursor {for entry in self.entries[target..self.cursor].iter().rev(){apply(entry,false)?;}}else{for entry in &self.entries[self.cursor..target]{apply(entry,true)?;}}
        next.validate()?;Ok((next,affected))
    }
    pub fn set_cursor(&mut self,cursor:usize){self.cursor=cursor;}
}
