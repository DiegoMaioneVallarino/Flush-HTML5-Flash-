//! Experimental discrete drawing exposures. No document ownership or persistence yet.
//! Frame indices are zero-based; intervals are half-open. All edits are checked
//! before mutation. The document will own ID allocation, transactions and catalogs.
use crate::{Time, MAX_TIME_PART};
use flush_types::{DrawingId, ElementId, EntityId, ExposureId, TrackId};
use std::collections::BTreeSet;

pub const MAX_EXPOSURES_PER_TRACK: usize = 4096;
pub const MAX_EXPOSURE_FRAMES: u64 = 1_000_000_000;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExposureError {
    InvalidGrid, InvalidRange, OutsideComposition, InvalidTime, Overlap,
    DuplicateIdentity, MissingExposure, WrongElement, MissingDrawing, BudgetExceeded,
}

/// Fixed composition grid for this in-memory track. Retiming is deliberately
/// absent: the future document must choose whether to preserve seconds or frames.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ExposureGrid { frames: u64, fps_n: u64, fps_d: u64 }
impl ExposureGrid {
    pub fn new(frames: u64, fps_n: u64, fps_d: u64) -> Result<Self, ExposureError> {
        let rate = Time::new(fps_n, fps_d).map_err(|_| ExposureError::InvalidGrid)?;
        if frames == 0 || frames > MAX_EXPOSURE_FRAMES || rate.numerator() == 0
            || frames as u128 * rate.denominator() as u128 > MAX_TIME_PART as u128 {
            return Err(ExposureError::InvalidGrid);
        }
        Ok(Self { frames, fps_n: rate.numerator(), fps_d: rate.denominator() })
    }
    pub fn frames(self) -> u64 { self.frames }
    pub fn fps(self) -> (u64, u64) { (self.fps_n, self.fps_d) }
    /// Includes the exclusive end boundary of the composition.
    pub fn boundary_time(self, frame: u64) -> Result<Time, ExposureError> {
        if frame > self.frames { return Err(ExposureError::OutsideComposition); }
        Time::from_frame(frame, self.fps_n, self.fps_d).map_err(|_| ExposureError::InvalidTime)
    }
    /// A subframe samples the drawing held by the containing frame.
    pub fn frame_at(self, time: Time) -> Result<u64, ExposureError> {
        if !time.valid() { return Err(ExposureError::InvalidTime); }
        if time >= self.boundary_time(self.frames)? { return Err(ExposureError::OutsideComposition); }
        time.frame_floor(self.fps_n, self.fps_d).map_err(|_| ExposureError::InvalidTime)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExposureContent { Drawing(DrawingId), Blank }
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Exposure {
    pub id: ExposureId,
    pub start: u64,
    pub end: u64,
    pub content: ExposureContent,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExposureSample {
    Gap,
    Blank(ExposureId),
    Drawing { exposure: ExposureId, drawing: DrawingId },
}

/// Borrowed membership supplied by the owning document/Element. The exposure
/// engine cannot prove this catalog authentic; it does not own drawing geometry.
#[derive(Debug, Clone, Copy)]
pub struct DrawingScope<'a> { pub element: ElementId, pub drawings: &'a BTreeSet<DrawingId> }

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExposureTrack {
    id: TrackId, entity: EntityId, element: ElementId, grid: ExposureGrid,
    intervals: Vec<Exposure>,
}
impl ExposureTrack {
    pub fn new(id: TrackId, entity: EntityId, element: ElementId, grid: ExposureGrid) -> Self {
        Self { id, entity, element, grid, intervals: Vec::new() }
    }
    pub fn id(&self) -> TrackId { self.id }
    pub fn entity(&self) -> EntityId { self.entity }
    pub fn element(&self) -> ElementId { self.element }
    pub fn grid(&self) -> ExposureGrid { self.grid }
    pub fn intervals(&self) -> &[Exposure] { &self.intervals }
    fn index(&self, id: ExposureId) -> Result<usize, ExposureError> {
        self.intervals.iter().position(|e| e.id == id).ok_or(ExposureError::MissingExposure)
    }
    fn check_range(&self, start: u64, end: u64) -> Result<(), ExposureError> {
        if start >= end { return Err(ExposureError::InvalidRange); }
        if end > self.grid.frames { return Err(ExposureError::OutsideComposition); }
        Ok(())
    }
    fn check_content(&self, content: ExposureContent, scope: DrawingScope<'_>) -> Result<(), ExposureError> {
        if scope.element != self.element { return Err(ExposureError::WrongElement); }
        if let ExposureContent::Drawing(id) = content {
            if !scope.drawings.contains(&id) { return Err(ExposureError::MissingDrawing); }
        }
        Ok(())
    }
    /// Revalidate before attaching to a document or after changing its catalog.
    pub fn validate(&self, scope: DrawingScope<'_>) -> Result<(), ExposureError> {
        if scope.element != self.element { return Err(ExposureError::WrongElement); }
        if self.intervals.len() > MAX_EXPOSURES_PER_TRACK { return Err(ExposureError::BudgetExceeded); }
        let mut ids = BTreeSet::new();
        let mut previous_end = 0;
        for e in &self.intervals {
            self.check_range(e.start, e.end)?;
            self.check_content(e.content, scope)?;
            if !ids.insert(e.id) { return Err(ExposureError::DuplicateIdentity); }
            if e.start < previous_end { return Err(ExposureError::Overlap); }
            previous_end = e.end;
        }
        Ok(())
    }
    /// Assign a new interval to an unoccupied range. No implicit overwrite or merge.
    pub fn insert(&mut self, exposure: Exposure, scope: DrawingScope<'_>) -> Result<(), ExposureError> {
        self.check_range(exposure.start, exposure.end)?;
        self.check_content(exposure.content, scope)?;
        if self.intervals.len() >= MAX_EXPOSURES_PER_TRACK { return Err(ExposureError::BudgetExceeded); }
        if self.intervals.iter().any(|e| e.id == exposure.id) { return Err(ExposureError::DuplicateIdentity); }
        let i = self.intervals.partition_point(|e| e.start < exposure.start);
        if (i > 0 && self.intervals[i-1].end > exposure.start)
            || (i < self.intervals.len() && self.intervals[i].start < exposure.end) {
            return Err(ExposureError::Overlap);
        }
        self.intervals.insert(i, exposure);
        Ok(())
    }
    /// Substitute a drawing (or mark the interval explicitly blank), keeping identity and time.
    pub fn set_content(&mut self, id: ExposureId, content: ExposureContent, scope: DrawingScope<'_>) -> Result<(), ExposureError> {
        let i = self.index(id)?;
        self.check_content(content, scope)?;
        self.intervals[i].content = content;
        Ok(())
    }
    /// Extend or shorten the end boundary without moving neighbors.
    pub fn resize_end(&mut self, id: ExposureId, end: u64) -> Result<(), ExposureError> {
        let i = self.index(id)?;
        self.check_range(self.intervals[i].start, end)?;
        if self.intervals.get(i+1).is_some_and(|next| next.start < end) { return Err(ExposureError::Overlap); }
        self.intervals[i].end = end;
        Ok(())
    }
    /// Split strictly inside the interval. Left identity survives; right ID is reserved by caller.
    pub fn split(&mut self, id: ExposureId, frame: u64, right_id: ExposureId) -> Result<(), ExposureError> {
        let i = self.index(id)?;
        let old = self.intervals[i];
        if frame <= old.start || frame >= old.end { return Err(ExposureError::InvalidRange); }
        if self.intervals.len() >= MAX_EXPOSURES_PER_TRACK { return Err(ExposureError::BudgetExceeded); }
        if self.intervals.iter().any(|e| e.id == right_id) { return Err(ExposureError::DuplicateIdentity); }
        self.intervals[i].end = frame;
        self.intervals.insert(i+1, Exposure { id: right_id, start: frame, ..old });
        Ok(())
    }
    /// Removing an interval creates an unassigned gap, not an explicit blank.
    pub fn remove(&mut self, id: ExposureId) -> Result<Exposure, ExposureError> {
        let i = self.index(id)?;
        Ok(self.intervals.remove(i))
    }
    pub fn sample_frame(&self, frame: u64) -> Result<ExposureSample, ExposureError> {
        if frame >= self.grid.frames { return Err(ExposureError::OutsideComposition); }
        let i = self.intervals.partition_point(|e| e.start <= frame);
        if i == 0 { return Ok(ExposureSample::Gap); }
        let e = self.intervals[i-1];
        if frame >= e.end { return Ok(ExposureSample::Gap); }
        Ok(match e.content {
            ExposureContent::Blank => ExposureSample::Blank(e.id),
            ExposureContent::Drawing(drawing) => ExposureSample::Drawing { exposure: e.id, drawing },
        })
    }
    pub fn sample_time(&self, time: Time) -> Result<ExposureSample, ExposureError> {
        self.sample_frame(self.grid.frame_at(time)?)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn eid(n: u128) -> ExposureId { ExposureId::from_u128(n).unwrap() }
    fn did(n: u128) -> DrawingId { DrawingId::from_u128(n).unwrap() }
    fn element(n: u128) -> ElementId { ElementId::from_u128(n).unwrap() }
    fn track() -> ExposureTrack {
        ExposureTrack::new(TrackId::from_u128(1).unwrap(), EntityId::from_u128(2).unwrap(), element(3), ExposureGrid::new(24, 24000, 1001).unwrap())
    }
    fn catalog() -> BTreeSet<DrawingId> { [did(10), did(11)].into_iter().collect() }
    fn scope(drawings: &BTreeSet<DrawingId>) -> DrawingScope<'_> { DrawingScope { element: element(3), drawings } }
    fn draw(id: u128, start: u64, end: u64) -> Exposure { Exposure { id: eid(id), start, end, content: ExposureContent::Drawing(did(10)) } }
    #[test]
    fn hold_blank_gap_and_boundaries() {
        let (mut t, c) = (track(), catalog());
        t.insert(draw(1,2,5),scope(&c)).unwrap();
        t.insert(Exposure { content: ExposureContent::Blank, ..draw(2,5,7) },scope(&c)).unwrap();
        assert_eq!(t.sample_frame(1),Ok(ExposureSample::Gap));
        for f in 2..5 { assert_eq!(t.sample_frame(f),Ok(ExposureSample::Drawing{exposure:eid(1),drawing:did(10)})); }
        assert_eq!(t.sample_frame(5),Ok(ExposureSample::Blank(eid(2))));
        assert_eq!(t.sample_frame(6),Ok(ExposureSample::Blank(eid(2))));
        assert_eq!(t.sample_frame(7),Ok(ExposureSample::Gap));
        assert_eq!(t.sample_frame(24),Err(ExposureError::OutsideComposition));
        assert_eq!(t.validate(scope(&c)),Ok(()));
    }
    #[test]
    fn exact_rational_subframe_seek() {
        let (mut t,c)=(track(),catalog());
        t.insert(draw(1,2,3),scope(&c)).unwrap();
        let g=t.grid();
        assert_eq!(g.fps(),(24000,1001));
        assert_eq!(g.boundary_time(2),Time::new(2002,24000).map_err(|_| ExposureError::InvalidTime));
        assert_eq!(t.sample_time(Time::new(5005,48000).unwrap()),t.sample_frame(2));
        assert_eq!(t.sample_time(g.boundary_time(3).unwrap()),Ok(ExposureSample::Gap));
        assert_eq!(t.sample_time(g.boundary_time(24).unwrap()),Err(ExposureError::OutsideComposition));
        assert_eq!(t.sample_time(Time::ZERO),Ok(ExposureSample::Gap));
    }
    #[test]
    fn sorted_insertion_and_overlap_atomic() {
        let (mut t,c)=(track(),catalog());
        t.insert(draw(2,8,10),scope(&c)).unwrap(); t.insert(draw(1,2,8),scope(&c)).unwrap();
        let before=t.clone();
        assert_eq!(t.insert(draw(3,7,9),scope(&c)),Err(ExposureError::Overlap));
        assert_eq!(t.insert(draw(1,10,11),scope(&c)),Err(ExposureError::DuplicateIdentity));
        assert_eq!(t.insert(draw(3,0,0),scope(&c)),Err(ExposureError::InvalidRange));
        assert_eq!(t.insert(draw(3,20,25),scope(&c)),Err(ExposureError::OutsideComposition));
        assert_eq!(t,before);
        assert_eq!(t.intervals().iter().map(|e| e.id).collect::<Vec<_>>(),vec![eid(1),eid(2)]);
    }
    #[test]
    fn membership_and_dangling_references() {
        let (mut t,mut c)=(track(),catalog());
        assert_eq!(t.insert(draw(1,0,4),DrawingScope{element:element(4),drawings:&c}),Err(ExposureError::WrongElement));
        t.insert(draw(1,0,4),scope(&c)).unwrap(); let before=t.clone();
        assert_eq!(t.set_content(eid(1),ExposureContent::Drawing(did(99)),scope(&c)),Err(ExposureError::MissingDrawing));
        assert_eq!(t,before);
        c.remove(&did(10)); assert_eq!(t.validate(scope(&c)),Err(ExposureError::MissingDrawing));
    }
    #[test]
    fn split_preserves_left_id_and_shared_drawing() {
        let (mut t,c)=(track(),catalog()); t.insert(draw(1,0,8),scope(&c)).unwrap();
        let before=t.clone();
        assert_eq!(t.split(eid(1),0,eid(2)),Err(ExposureError::InvalidRange));
        assert_eq!(t.split(eid(1),8,eid(2)),Err(ExposureError::InvalidRange));
        assert_eq!(t.split(eid(1),4,eid(1)),Err(ExposureError::DuplicateIdentity));
        assert_eq!(t,before);
        t.split(eid(1),4,eid(2)).unwrap();
        assert_eq!(t.intervals(),&[draw(1,0,4),draw(2,4,8)]);
        t.set_content(eid(2),ExposureContent::Drawing(did(11)),scope(&c)).unwrap();
        assert_eq!(t.sample_frame(3),Ok(ExposureSample::Drawing{exposure:eid(1),drawing:did(10)}));
        assert_eq!(t.sample_frame(4),Ok(ExposureSample::Drawing{exposure:eid(2),drawing:did(11)}));
    }
    #[test]
    fn resize_without_ripple_and_remove() {
        let (mut t,c)=(track(),catalog()); t.insert(draw(1,0,3),scope(&c)).unwrap(); t.insert(draw(2,8,10),scope(&c)).unwrap();
        let before=t.clone(); assert_eq!(t.resize_end(eid(1),9),Err(ExposureError::Overlap)); assert_eq!(t,before);
        t.resize_end(eid(1),8).unwrap(); t.resize_end(eid(1),2).unwrap();
        assert_eq!(t.sample_frame(2),Ok(ExposureSample::Gap));
        t.set_content(eid(2),ExposureContent::Blank,scope(&c)).unwrap();
        assert_eq!(t.sample_frame(8),Ok(ExposureSample::Blank(eid(2))));
        assert_eq!(t.remove(eid(2)).unwrap().content,ExposureContent::Blank);
        assert_eq!(t.sample_frame(8),Ok(ExposureSample::Gap));
        assert_eq!(t.remove(eid(2)),Err(ExposureError::MissingExposure));
    }
    #[test]
    fn grid_and_budget_limits() {
        assert!(ExposureGrid::new(0,24,1).is_err()); assert!(ExposureGrid::new(24,0,1).is_err());
        assert!(ExposureGrid::new(24,24,0).is_err()); assert!(ExposureGrid::new(MAX_EXPOSURE_FRAMES+1,24,1).is_err());
        assert!(ExposureGrid::new(MAX_EXPOSURE_FRAMES,1,MAX_TIME_PART).is_err());
        assert_eq!(ExposureGrid::new(24,48,2).unwrap().fps(),(24,1));
        let c=catalog(); let mut t=ExposureTrack::new(TrackId::from_u128(1).unwrap(),EntityId::from_u128(2).unwrap(),element(3),ExposureGrid::new(10000,24,1).unwrap());
        for i in 0..MAX_EXPOSURES_PER_TRACK { t.insert(draw(i as u128+1,2*i as u64,2*i as u64+2),scope(&c)).unwrap(); }
        let before=t.clone(); assert_eq!(t.insert(draw(9000,9000,9001),scope(&c)),Err(ExposureError::BudgetExceeded));
        assert_eq!(t.split(eid(1),1,eid(9000)),Err(ExposureError::BudgetExceeded)); assert_eq!(t,before);
    }
    #[test]
    fn independent_tracks_share_drawing_without_geometry_copy() {
        let (mut a,c)=(track(),catalog()); let mut b=ExposureTrack::new(TrackId::from_u128(7).unwrap(),EntityId::from_u128(8).unwrap(),element(3),a.grid());
        a.insert(draw(1,0,4),scope(&c)).unwrap(); b.insert(draw(2,2,7),scope(&c)).unwrap();
        a.set_content(eid(1),ExposureContent::Blank,scope(&c)).unwrap();
        assert_eq!(b.sample_frame(2),Ok(ExposureSample::Drawing{exposure:eid(2),drawing:did(10)}));
        assert_ne!(a.entity(),b.entity()); assert_eq!(a.element(),b.element());
    }
}
