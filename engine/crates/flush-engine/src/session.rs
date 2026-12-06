use std::collections::VecDeque;
use flush_commands::{Access,CommandError,Dispatcher,Envelope,Outcome,OutcomeKind};
use flush_document::Project;
use flush_types::ProjectId;
use crate::query::{self, Query, Projection};
pub const EVENT_CAPACITY:usize=128;
#[derive(Debug,Clone,PartialEq,Eq)]
pub enum SessionError { Command(CommandError), WrongSession, InvalidQuery, ReadDenied, FutureRevision, Persistence(String) }
impl From<CommandError> for SessionError { fn from(e:CommandError)->Self{Self::Command(e)} }
#[derive(Debug,Clone,PartialEq,Eq)]
pub struct ChangeEvent { pub revision:u64,pub outcome:Outcome }
#[derive(Debug,Clone,PartialEq,Eq)]
pub enum EventBatch { Changes{revision:u64,events:Vec<ChangeEvent>}, Resync{revision:u64} }
/// A host chooses the session identity, and grants access independently of request payload.
/// &mut self serializes writes. No document mutation or dispatcher reference escapes.
pub struct Session { id:u128, dispatcher:Dispatcher, events:VecDeque<ChangeEvent> }
impl Session {
    pub fn new(id:u128,project:Project)->Result<Self,SessionError>{
        if id==0{return Err(SessionError::WrongSession);}
        Ok(Self{id,dispatcher:Dispatcher::new(project)?,events:VecDeque::new()})
    }
    #[cfg(feature="wire")]
    pub(crate) fn project_for_save(&self)->&Project{self.dispatcher.project()}
    pub fn id(&self)->u128{self.id}
    pub fn project_id(&self)->ProjectId{self.dispatcher.project().id()}
    pub fn revision(&self)->u64{self.dispatcher.revision()}
    fn check(&self,id:u128,access:Access)->Result<(),SessionError>{if id!=self.id{return Err(SessionError::WrongSession);}if !access.read_document{return Err(SessionError::ReadDenied);}Ok(())}
    pub fn dispatch(&mut self,id:u128,envelope:Envelope,access:Access)->Result<Outcome,SessionError>{
        self.check(id,access)?;
        let result=self.dispatcher.dispatch(envelope,access)?;
        if matches!(result.kind,OutcomeKind::Committed|OutcomeKind::HistoryMoved){
            self.events.push_back(ChangeEvent{revision:result.revision,outcome:result.clone()});
            if self.events.len()>EVENT_CAPACITY{self.events.pop_front();}
        }
        Ok(result)
    }
    pub fn query(&self,id:u128,query:Query,access:Access)->Result<Projection,SessionError>{self.check(id,access)?;query::project(&self.dispatcher,query)}
    /// Polling from the last observed revision. A gap is never silently truncated.
    pub fn events_since(&self,id:u128,after:u64,access:Access)->Result<EventBatch,SessionError>{
        self.check(id,access)?;let revision=self.revision();
        if after>revision{return Err(SessionError::FutureRevision);}
        if self.events.front().is_some_and(|e|after<e.revision.saturating_sub(1)){return Ok(EventBatch::Resync{revision});}
        Ok(EventBatch::Changes{revision,events:self.events.iter().filter(|e|e.revision>after).cloned().collect()})
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use flush_commands::{Command,Context,Edit};
    use flush_document::{SceneSettings,PositiveRational};
    fn access()->Access{Access{read_document:true,edit_document:true,context:Context::Project}}
    fn fixture()->Session{Session::new(1,Project::new(ProjectId::from_u128(99).unwrap(),"Test".into(),settings(640)).unwrap()).unwrap()}
    fn settings(width:u32)->SceneSettings{SceneSettings::from_frames(width,480,PositiveRational::new(24,1).unwrap(),48).unwrap()}
    fn scene(s:&Session)->flush_types::CompositionId{match s.query(1,Query::Summary,access()).unwrap().data{query::Data::Summary{scenes,..}=>scenes[0].id,_=>panic!()}}
    fn edit(s:&Session,width:u32)->Envelope{Envelope{request_id:1,project_id:s.project_id(),expected_revision:s.revision(),command:Command::Edit(Edit::Configure{composition:scene(s),settings:settings(width)})}}
    #[test]fn committed_and_noop_events(){let mut s=fixture();let e=edit(&s,640);s.dispatch(1,e,access()).unwrap();assert_eq!(s.revision(),0);let e=edit(&s,800);s.dispatch(1,e,access()).unwrap();assert!(matches!(s.events_since(1,0,access()).unwrap(),EventBatch::Changes{revision:1,events} if events.len()==1));}
    #[test]fn wrong_session_and_access(){let mut s=fixture();let e=edit(&s,800);assert_eq!(s.dispatch(2,e.clone(),access()),Err(SessionError::WrongSession));let denied=Access{read_document:false,..access()};assert_eq!(s.query(1,Query::Summary,denied),Err(SessionError::ReadDenied));assert_eq!(s.dispatch(1,e,Access{edit_document:false,..access()}),Err(SessionError::Command(CommandError::PermissionDenied)));assert_eq!(s.revision(),0);}
    #[test]fn stale_and_undo(){let mut s=fixture();let e=edit(&s,800);s.dispatch(1,e.clone(),access()).unwrap();assert!(matches!(s.dispatch(1,e,access()),Err(SessionError::Command(CommandError::StaleRevision{..}))));let e=Envelope{request_id:2,project_id:s.project_id(),expected_revision:1,command:Command::Undo};s.dispatch(1,e,access()).unwrap();assert_eq!(s.revision(),2);assert!(matches!(s.events_since(1,0,access()).unwrap(),EventBatch::Changes{events,..} if events.len()==2));}
    #[test]fn gap_and_future(){let mut s=fixture();for i in 0..130{let e=edit(&s,800+i);s.dispatch(1,e,access()).unwrap();}assert_eq!(s.events_since(1,0,access()).unwrap(),EventBatch::Resync{revision:130});assert!(matches!(s.events_since(1,2,access()).unwrap(),EventBatch::Changes{events,..} if events.len()==128));assert_eq!(s.events_since(1,131,access()),Err(SessionError::FutureRevision));}
}
