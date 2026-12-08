//! Experimental DRW command session over one Element and its complete track set.
//! Not registered in Project Dispatcher, wire, or persistent ProjectSnapshot.
//! Resource catalogs and track attachments are provisioned by a trusted owner.
use crate::{Access, Context};
use flush_animation::{Exposure, ExposureContent, ExposureError, ExposureTrack};
use flush_document::drawings::{DrawingError, DrawingResources, Element};
use flush_types::{AssetId, DrawingId, ExposureId, GeometryId, TrackId};
use std::collections::{BTreeMap, BTreeSet};

pub const MAX_TRACKS: usize = 64;
pub const MAX_INTERVALS: usize = 16_384;
pub const MAX_SESSION_IDS: usize = 16_384;
pub const MAX_HISTORY: usize = 32;
pub const MAX_ART_REFERENCES: usize = 16_384;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DrawingEdit {
    Create { id: DrawingId, name: String },
    Duplicate { source: DrawingId, id: DrawingId, name: String, remap: BTreeMap<GeometryId, GeometryId> },
    Delete { id: DrawingId },
    Rename { id: DrawingId, name: String },
    Assign { track: TrackId, exposure: Exposure },
    Extend { track: TrackId, id: ExposureId, end: u64 },
    Split { track: TrackId, id: ExposureId, frame: u64, right: ExposureId },
    Clear { track: TrackId, id: ExposureId },
    Substitute { track: TrackId, id: ExposureId, drawing: DrawingId },
}
impl DrawingEdit {
    pub fn id(&self) -> &'static str { match self {
        Self::Create{..}=>"DRW-001", Self::Duplicate{..}=>"DRW-002", Self::Delete{..}=>"DRW-003",
        Self::Rename{..}=>"DRW-004", Self::Assign{..}=>"DRW-005", Self::Extend{..}=>"DRW-006",
        Self::Split{..}=>"DRW-007", Self::Clear{..}=>"DRW-008", Self::Substitute{..}=>"DRW-009",
    } }
    pub fn context(&self) -> Context { match self {
        Self::Create{..}|Self::Duplicate{..}|Self::Delete{..}|Self::Rename{..}=>Context::Object,
        _=>Context::Timeline,
    } }
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DrawingCommandError {
    Drawing(DrawingError), Exposure(ExposureError), MissingTrack, DuplicateIdentity,
    WrongElement, WrongGrid, PermissionDenied, WrongContext, StaleRevision,
    RevisionExhausted, BudgetExceeded,
}
impl From<DrawingError> for DrawingCommandError { fn from(e: DrawingError)->Self {Self::Drawing(e)} }
impl From<ExposureError> for DrawingCommandError { fn from(e: ExposureError)->Self {Self::Exposure(e)} }
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DrawingOutcome { Committed, NoChange, HistoryMoved }
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DrawingState { element: Element, tracks: Vec<ExposureTrack> }
impl DrawingState {
    pub fn element(&self)->&Element {&self.element}
    pub fn tracks(&self)->&[ExposureTrack] {&self.tracks}
    pub fn track(&self,id:TrackId)->Option<&ExposureTrack> {self.tracks.iter().find(|t|t.id()==id)}
    fn track_mut(&mut self,id:TrackId)->Result<&mut ExposureTrack,DrawingCommandError> {
        self.tracks.iter_mut().find(|t|t.id()==id).ok_or(DrawingCommandError::MissingTrack)
    }
    fn validate(&self,r:DrawingResources<'_>)->Result<(),DrawingCommandError> {
        if self.tracks.len()>MAX_TRACKS {return Err(DrawingCommandError::BudgetExceeded);}
        let mut tracks=BTreeSet::new(); let mut entities=BTreeSet::new(); let mut exposures=BTreeSet::new();
        let mut count=0usize;
        for t in &self.tracks {
            if t.element()!=self.element.id() {return Err(DrawingCommandError::WrongElement);}
            if self.tracks.first().is_some_and(|first| first.grid()!=t.grid()) {return Err(DrawingCommandError::WrongGrid);}
            if !tracks.insert(t.id()) || !entities.insert(t.entity()) {return Err(DrawingCommandError::DuplicateIdentity);}
            count+=t.intervals().len();
            if count>MAX_INTERVALS {return Err(DrawingCommandError::BudgetExceeded);}
            for e in t.intervals() {if !exposures.insert(e.id) {return Err(DrawingCommandError::DuplicateIdentity);}}
        }
        let mut art_count=0usize;
        for d in self.element.drawings().values() {
            for l in d.art_layers().layers() { art_count=art_count.checked_add(l.content().len()).ok_or(DrawingCommandError::BudgetExceeded)?; }
            if art_count>MAX_ART_REFERENCES {return Err(DrawingCommandError::BudgetExceeded);}
        }
        self.element.validate(r,&self.tracks)?; Ok(())
    }
}
/// The session owns all attached tracks, preventing incomplete deletion checks.
/// History is bounded snapshot history, deliberately separate from Project history.
/// IDs introduced here cannot be reused even after undo and branch replacement.
pub struct DrawingSession {
    states: Vec<DrawingState>, cursor: usize, revision: u64,
    geometries: BTreeSet<GeometryId>, raster_assets: BTreeSet<AssetId>,
    used_drawings: BTreeSet<DrawingId>, used_exposures: BTreeSet<ExposureId>,
}
fn reserve<T:Ord+Copy>(used:&mut BTreeSet<T>,id:T)->Result<(),DrawingCommandError> {
    if used.contains(&id) {return Err(DrawingCommandError::DuplicateIdentity);}
    if used.len()>=MAX_SESSION_IDS {return Err(DrawingCommandError::BudgetExceeded);}
    used.insert(id); Ok(())
}
impl DrawingSession {
    pub fn new(element:Element,tracks:Vec<ExposureTrack>,geometries:BTreeSet<GeometryId>,raster_assets:BTreeSet<AssetId>)->Result<Self,DrawingCommandError> {
        let state=DrawingState{element,tracks};
        state.validate(DrawingResources{geometries:&geometries,raster_assets:&raster_assets})?;
        let used_drawings=state.element.drawings().keys().copied().collect();
        let used_exposures=state.tracks.iter().flat_map(|t|t.intervals()).map(|e|e.id).collect();
        Ok(Self{states:vec![state],cursor:0,revision:0,geometries,raster_assets,used_drawings,used_exposures})
    }
    pub fn state(&self)->&DrawingState {&self.states[self.cursor]}
    pub fn revision(&self)->u64 {self.revision}
    pub fn history_cursor(&self)->usize {self.cursor}
    pub fn can_undo(&self)->bool {self.cursor>0}
    pub fn can_redo(&self)->bool {self.cursor+1<self.states.len()}
    fn resources(&self)->DrawingResources<'_> {DrawingResources{geometries:&self.geometries,raster_assets:&self.raster_assets}}
    fn authorize(&self,expected:u64,access:Access)->Result<(),DrawingCommandError> {
        if !access.read_document || !access.edit_document {return Err(DrawingCommandError::PermissionDenied);}
        if expected!=self.revision {return Err(DrawingCommandError::StaleRevision);}
        if !matches!(access.context,Context::Object|Context::Timeline) {return Err(DrawingCommandError::WrongContext);}
        Ok(())
    }
    /// One edit per commit. All state and identity reservations are staged before publication.
    pub fn dispatch(&mut self,expected:u64,access:Access,edit:DrawingEdit)->Result<DrawingOutcome,DrawingCommandError> {
        self.authorize(expected,access)?;
        if access.context!=edit.context() {return Err(DrawingCommandError::WrongContext);}
        let mut next=self.state().clone(); let mut drawings=self.used_drawings.clone(); let mut exposures=self.used_exposures.clone();
        match edit {
            DrawingEdit::Create{id,name}=>{reserve(&mut drawings,id)?;next.element.create(id,name)?;},
            DrawingEdit::Duplicate{source,id,name,remap}=>{reserve(&mut drawings,id)?;next.element.duplicate(source,id,name,&remap,self.resources())?;},
            DrawingEdit::Delete{id}=>{next.element.remove(id,&next.tracks)?;},
            DrawingEdit::Rename{id,name}=>next.element.rename_drawing(id,name)?,
            DrawingEdit::Assign{track,exposure}=>{
                reserve(&mut exposures,exposure.id)?;
                let scope=next.element.scope();
                next.tracks.iter_mut().find(|t|t.id()==track).ok_or(DrawingCommandError::MissingTrack)?.insert(exposure,scope)?;
            },
            DrawingEdit::Extend{track,id,end}=>next.track_mut(track)?.resize_end(id,end)?,
            DrawingEdit::Split{track,id,frame,right}=>{reserve(&mut exposures,right)?;next.track_mut(track)?.split(id,frame,right)?;},
            DrawingEdit::Clear{track,id}=>{
                let scope=next.element.scope();
                next.tracks.iter_mut().find(|t|t.id()==track).ok_or(DrawingCommandError::MissingTrack)?.set_content(id,ExposureContent::Blank,scope)?;
            },
            DrawingEdit::Substitute{track,id,drawing}=>{
                let scope=next.element.scope();
                next.tracks.iter_mut().find(|t|t.id()==track).ok_or(DrawingCommandError::MissingTrack)?.set_content(id,ExposureContent::Drawing(drawing),scope)?;
            },
        }
        next.validate(self.resources())?;
        if &next==self.state() {return Ok(DrawingOutcome::NoChange);}
        let revision=self.revision.checked_add(1).ok_or(DrawingCommandError::RevisionExhausted)?;
        self.states.truncate(self.cursor+1); self.states.push(next); self.cursor+=1;
        if self.states.len()>MAX_HISTORY+1 {self.states.remove(0);self.cursor-=1;}
        self.used_drawings=drawings; self.used_exposures=exposures; self.revision=revision;
        Ok(DrawingOutcome::Committed)
    }
    pub fn undo(&mut self,expected:u64,access:Access)->Result<DrawingOutcome,DrawingCommandError> {
        self.authorize(expected,access)?;
        if !self.can_undo() {return Ok(DrawingOutcome::NoChange);}
        self.move_history(self.cursor-1)
    }
    pub fn redo(&mut self,expected:u64,access:Access)->Result<DrawingOutcome,DrawingCommandError> {
        self.authorize(expected,access)?;
        if !self.can_redo() {return Ok(DrawingOutcome::NoChange);}
        self.move_history(self.cursor+1)
    }
    fn move_history(&mut self,target:usize)->Result<DrawingOutcome,DrawingCommandError> {
        self.states[target].validate(self.resources())?;
        let revision=self.revision.checked_add(1).ok_or(DrawingCommandError::RevisionExhausted)?;
        self.cursor=target;self.revision=revision;Ok(DrawingOutcome::HistoryMoved)
    }
}
