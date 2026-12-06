use flush_document::{DocumentError,Project};
use flush_math::MathError;
use flush_types::ProjectId;
use crate::{transaction::{self,Edit,ChangeSet},history::{History,HistoryEntry}};
#[derive(Debug,Clone,PartialEq,Eq)]
pub enum CommandError { Document(DocumentError),Math(MathError),InvalidPayload,Unsupported,WrongProject,WrongContext,PermissionDenied,StaleRevision{expected:u64,actual:u64},RevisionExhausted,NothingToUndo,NothingToRedo,UnknownHistoryEntry,BudgetExceeded }
impl From<DocumentError> for CommandError{fn from(e:DocumentError)->Self{Self::Document(e)}}
impl From<MathError> for CommandError{fn from(e:MathError)->Self{Self::Math(e)}}
impl std::fmt::Display for CommandError{fn fmt(&self,f:&mut std::fmt::Formatter<'_>)->std::fmt::Result{write!(f,"command error: {self:?}")}}
impl std::error::Error for CommandError{}
#[derive(Debug,Clone,Copy,PartialEq,Eq)]
pub enum Context { Project,Object,Timeline,Other }
/// Trusted host supplies access; never deserialize permissions from an untrusted command.
#[derive(Debug,Clone,Copy)]
pub struct Access { pub read_document:bool,pub edit_document:bool,pub context:Context }
#[derive(Debug,Clone,PartialEq)]
pub enum Command { Edit(Edit), Batch{label:String,edits:Vec<Edit>},Validate{project_id:ProjectId},Undo,Redo,NavigateHistory{entry_id:u64} }
impl Command { pub fn id(&self)->&'static str {match self{Self::Edit(e)=>e.id(),Self::Batch{..}=>"internal.transaction",Self::Validate{..}=>"DOC-009",Self::Undo=>"EDT-001",Self::Redo=>"EDT-002",Self::NavigateHistory{..}=>"EDT-010"}} }
#[derive(Debug,Clone,PartialEq)]
pub struct Envelope { pub request_id:u128,pub project_id:ProjectId,pub expected_revision:u64,pub command:Command }
#[derive(Debug,Clone,Copy,PartialEq,Eq)]
pub enum OutcomeKind { Committed,NoChange,Validated,HistoryMoved }
#[derive(Debug,Clone,PartialEq,Eq)]
pub struct Outcome { pub request_id:u128,pub command_id:&'static str,pub revision:u64,pub kind:OutcomeKind,pub history_cursor:usize,pub changes:ChangeSet }
/// Detached preview, never mutates committed data. Dropping it cancels the gesture.
#[derive(Debug)]
pub struct Preview { envelope:Envelope,project:Project }
impl Preview {pub fn project(&self)->&Project{&self.project}}
/// Single synchronous mutation owner; no mutable document reference escapes.
pub struct Dispatcher { project:Project,revision:u64,history:History }
impl Dispatcher {
    pub fn new(project:Project)->Result<Self,CommandError>{project.validate()?;Ok(Self{project,revision:0,history:History::default()})}
    pub fn project(&self)->&Project{&self.project}
    pub fn revision(&self)->u64{self.revision}
    pub fn history(&self)->&[HistoryEntry]{self.history.entries()}
    pub fn history_cursor(&self)->usize{self.history.cursor()}
    fn authorize(&self,e:&Envelope,a:Access)->Result<(),CommandError>{
        if e.request_id==0{return Err(CommandError::InvalidPayload);}
        if e.project_id!=self.project.id(){return Err(CommandError::WrongProject);}
        if e.expected_revision!=self.revision{return Err(CommandError::StaleRevision{expected:e.expected_revision,actual:self.revision});}
        if !a.read_document||(!matches!(&e.command,Command::Validate{..})&&!a.edit_document){return Err(CommandError::PermissionDenied);}
        let check=|edit:&Edit|{let required=if matches!(edit,Edit::Configure{..}){Context::Project}else if matches!(edit,Edit::CreateTrack{..}|Edit::RemoveTrack{..}|Edit::CreateKey{..}|Edit::RemoveKey{..}|Edit::MoveKey{..}|Edit::KeyValue{..}|Edit::KeyInterpolation{..}){Context::Timeline}else{Context::Object};if a.context==required{Ok(())}else{Err(CommandError::WrongContext)}};
        match &e.command {Command::Edit(edit)=>check(edit)?,Command::Batch{label,edits}=>{if label.trim().is_empty()||label.len()>128||label.contains('\0')||edits.is_empty()||edits.len()>transaction::MAX_EDITS{return Err(CommandError::InvalidPayload);}for edit in edits{check(edit)?;}},Command::Validate{..}=>if a.context!=Context::Project{return Err(CommandError::WrongContext);},_=>if a.context==Context::Other{return Err(CommandError::WrongContext);}}
        Ok(())
    }
    fn edits(c:&Command)->Result<(&[Edit],String),CommandError>{match c{Command::Edit(e)=>Ok((std::slice::from_ref(e),e.id().into())),Command::Batch{label,edits}=>Ok((edits,label.clone())),_=>Err(CommandError::Unsupported)}}
    fn outcome(&self,e:&Envelope,kind:OutcomeKind,changes:ChangeSet)->Outcome{Outcome{request_id:e.request_id,command_id:e.command.id(),revision:self.revision,kind,history_cursor:self.history.cursor(),changes}}
    pub fn preview(&self,e:Envelope,a:Access)->Result<Preview,CommandError>{self.authorize(&e,a)?;let (edits,_)=Self::edits(&e.command)?;let (project,_)=transaction::stage(&self.project,edits)?;Ok(Preview{envelope:e,project})}
    pub fn commit_preview(&mut self,preview:Preview,a:Access)->Result<Outcome,CommandError>{self.dispatch(preview.envelope,a)}
    pub fn dispatch(&mut self,e:Envelope,a:Access)->Result<Outcome,CommandError>{
        self.authorize(&e,a)?;
        match &e.command {
            Command::Validate{project_id}=>{crate::doc::validate(&self.project,*project_id)?;Ok(self.outcome(&e,OutcomeKind::Validated,ChangeSet::default()))},
            Command::Undo|Command::Redo|Command::NavigateHistory{..}=>{
                let target=crate::edt::target(&self.history,&e.command)?;
                if target==self.history.cursor(){return Ok(self.outcome(&e,OutcomeKind::NoChange,ChangeSet::default()));}
                let revision=self.revision.checked_add(1).ok_or(CommandError::RevisionExhausted)?;
                let (next,changes)=self.history.stage(&self.project,target)?;
                self.project=next;self.history.set_cursor(target);self.revision=revision;
                Ok(self.outcome(&e,OutcomeKind::HistoryMoved,changes))
            },
            _=>{
                let (edits,label)=Self::edits(&e.command)?;let (next,patches)=transaction::stage(&self.project,edits)?;
                if patches.is_empty(){return Ok(self.outcome(&e,OutcomeKind::NoChange,ChangeSet::default()));}
                let revision=self.revision.checked_add(1).ok_or(CommandError::RevisionExhausted)?;
                let changes=transaction::changes(&patches);
                let entry=HistoryEntry{id:revision,label,command_ids:edits.iter().map(Edit::id).collect(),patch_count:patches.len(),patches};
                self.project=next;self.history.push(entry);self.revision=revision;
                Ok(self.outcome(&e,OutcomeKind::Committed,changes))
            }
        }
    }
}
