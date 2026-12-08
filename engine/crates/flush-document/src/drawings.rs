//! Experimental Element/Drawing ownership. One Element can be shared by many
//! exposure tracks. Geometry/assets and the global allocator remain external.
//! This model is not part of ProjectSnapshot yet.
use crate::art_layers::{ArtContent, ArtLayerError, ArtLayers};
use flush_animation::{DrawingScope, ExposureContent, ExposureError, ExposureSample, ExposureTrack};
use flush_types::{AssetId, DrawingId, ElementId, ExposureId, GeometryId};
use std::collections::{BTreeMap, BTreeSet};

pub const MAX_DRAWING_IDENTITIES: usize = 4096;
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DrawingError {
    InvalidName, DuplicateIdentity, MissingDrawing, ReferencedDrawing,
    MissingGeometry, MissingRaster, GeometryAlreadyOwned, InvalidRemap,
    BudgetExceeded, Art(ArtLayerError), Exposure(ExposureError),
}
impl From<ArtLayerError> for DrawingError {
    fn from(error: ArtLayerError) -> Self { Self::Art(error) }
}
impl From<ExposureError> for DrawingError {
    fn from(error: ExposureError) -> Self { Self::Exposure(error) }
}
fn check_name(name: &str) -> Result<(), DrawingError> {
    if name.trim().is_empty() || name.len() > 1024 || name.contains('\0') {
        Err(DrawingError::InvalidName)
    } else { Ok(()) }
}
/// The future document must supply authentic resource catalogs. Raster entries
/// identify existing assets, not mutable per-drawing raster buffers.
#[derive(Debug, Clone, Copy)]
pub struct DrawingResources<'a> {
    pub geometries: &'a BTreeSet<GeometryId>,
    pub raster_assets: &'a BTreeSet<AssetId>,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Drawing { id: DrawingId, name: String, art: ArtLayers }
impl Drawing {
    pub fn id(&self) -> DrawingId { self.id }
    pub fn name(&self) -> &str { &self.name }
    pub fn art_layers(&self) -> &ArtLayers { &self.art }
}
/// Both explicit blanks and unassigned gaps remain distinct on evaluation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ResolvedDrawing<'a> {
    Gap, Blank(ExposureId), Drawing { exposure: ExposureId, drawing: &'a Drawing },
}
/// Local ownership, not a global ID allocator. Retired IDs cannot be reused in
/// this Element instance. The document must enforce cross-Element uniqueness.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Element {
    id: ElementId, name: String, drawings: BTreeMap<DrawingId, Drawing>,
    active_ids: BTreeSet<DrawingId>, retired: BTreeSet<DrawingId>,
}
impl Element {
    pub fn new(id: ElementId, name: String) -> Result<Self, DrawingError> {
        check_name(&name)?;
        Ok(Self { id, name, drawings: BTreeMap::new(), active_ids: BTreeSet::new(), retired: BTreeSet::new() })
    }
    pub fn id(&self) -> ElementId { self.id }
    pub fn name(&self) -> &str { &self.name }
    pub fn rename(&mut self, name: String) -> Result<(), DrawingError> {
        check_name(&name)?; self.name = name; Ok(())
    }
    pub fn drawings(&self) -> &BTreeMap<DrawingId, Drawing> { &self.drawings }
    pub fn drawing(&self, id: DrawingId) -> Option<&Drawing> { self.drawings.get(&id) }
    pub fn scope(&self) -> DrawingScope<'_> { DrawingScope { element: self.id, drawings: &self.active_ids } }
    fn check_new(&self, id: DrawingId, name: &str) -> Result<(), DrawingError> {
        check_name(name)?;
        if self.active_ids.contains(&id) || self.retired.contains(&id) { return Err(DrawingError::DuplicateIdentity); }
        if self.active_ids.len() + self.retired.len() >= MAX_DRAWING_IDENTITIES { return Err(DrawingError::BudgetExceeded); }
        Ok(())
    }
    fn add(&mut self, drawing: Drawing) {
        self.active_ids.insert(drawing.id);
        self.drawings.insert(drawing.id, drawing);
    }
    pub fn create(&mut self, id: DrawingId, name: String) -> Result<(), DrawingError> {
        self.check_new(id, &name)?;
        self.add(Drawing { id, name, art: ArtLayers::default() }); Ok(())
    }
    pub fn rename_drawing(&mut self, id: DrawingId, name: String) -> Result<(), DrawingError> {
        check_name(&name)?;
        self.drawings.get_mut(&id).ok_or(DrawingError::MissingDrawing)?.name = name; Ok(())
    }
    fn check_art(&self, art: &ArtLayers, except: Option<DrawingId>, resources: DrawingResources<'_>) -> Result<(), DrawingError> {
        art.validate()?;
        let occupied: BTreeSet<GeometryId> = self.drawings.values().filter(|d| Some(d.id) != except)
            .flat_map(|d| geometry_ids(&d.art)).collect();
        for layer in art.layers() {
            for content in layer.content() {
                match *content {
                    ArtContent::Geometry(id) => {
                        if !resources.geometries.contains(&id) { return Err(DrawingError::MissingGeometry); }
                        if occupied.contains(&id) { return Err(DrawingError::GeometryAlreadyOwned); }
                    }
                    ArtContent::Raster(id) => if !resources.raster_assets.contains(&id) { return Err(DrawingError::MissingRaster); },
                }
            }
        }
        Ok(())
    }
    /// Owner-level replacement, not a UI operation. Caller edits a cloned ArtLayers
    /// through its checked APIs and must enforce document/command permissions.
    pub fn replace_art_layers(&mut self, id: DrawingId, art: ArtLayers, resources: DrawingResources<'_>) -> Result<(), DrawingError> {
        if !self.active_ids.contains(&id) { return Err(DrawingError::MissingDrawing); }
        self.check_art(&art, Some(id), resources)?;
        self.drawings.get_mut(&id).expect("active id index").art = art;
        Ok(())
    }
    /// Duplicate surface membership and metadata, not the geometry data itself.
    /// Caller must have prepared independent geometry resources (including fresh
    /// vertex/segment IDs); every source GeometryId maps to a distinct fresh ID.
    /// Existing raster asset references may be shared. No new exposure is made.
    pub fn duplicate(&mut self, source: DrawingId, id: DrawingId, name: String,
        remap: &BTreeMap<GeometryId, GeometryId>, resources: DrawingResources<'_>) -> Result<(), DrawingError> {
        self.check_new(id, &name)?;
        let original = self.drawing(source).ok_or(DrawingError::MissingDrawing)?;
        self.check_art(&original.art, Some(source), resources)?;
        let originals: BTreeSet<_> = geometry_ids(&original.art).collect();
        let destinations: BTreeSet<_> = remap.values().copied().collect();
        if remap.keys().copied().collect::<BTreeSet<_>>() != originals
            || destinations.len() != remap.len() || !destinations.is_disjoint(&originals) {
            return Err(DrawingError::InvalidRemap);
        }
        let art = original.art.remap_geometry(remap).ok_or(DrawingError::InvalidRemap)?;
        self.check_art(&art, None, resources)?;
        self.add(Drawing { id, name, art }); Ok(())
    }
    /// Validate all supplied tracks for this Element before deletion. The caller
    /// must supply the complete owner track set. Unrelated Elements are ignored.
    /// Does not delete external geometry/assets or implicitly blank exposures.
    pub fn remove(&mut self, id: DrawingId, tracks: &[ExposureTrack]) -> Result<Drawing, DrawingError> {
        if !self.active_ids.contains(&id) { return Err(DrawingError::MissingDrawing); }
        for track in tracks.iter().filter(|t| t.element() == self.id) {
            track.validate(self.scope())?;
            if track.intervals().iter().any(|e| e.content == ExposureContent::Drawing(id)) {
                return Err(DrawingError::ReferencedDrawing);
            }
        }
        self.active_ids.remove(&id); self.retired.insert(id);
        Ok(self.drawings.remove(&id).expect("active id index"))
    }
    pub fn validate(&self, resources: DrawingResources<'_>, tracks: &[ExposureTrack]) -> Result<(), DrawingError> {
        check_name(&self.name)?;
        let mut owned = BTreeSet::new();
        for drawing in self.drawings.values() {
            check_name(&drawing.name)?; drawing.art.validate()?;
            for layer in drawing.art.layers() {
                for content in layer.content() {
                    match *content {
                        ArtContent::Geometry(id) => {
                            if !resources.geometries.contains(&id) { return Err(DrawingError::MissingGeometry); }
                            if !owned.insert(id) { return Err(DrawingError::GeometryAlreadyOwned); }
                        }
                        ArtContent::Raster(id) => if !resources.raster_assets.contains(&id) { return Err(DrawingError::MissingRaster); },
                    }
                }
            }
        }
        for track in tracks.iter().filter(|t| t.element() == self.id) { track.validate(self.scope())?; }
        Ok(())
    }
    /// Resolve an exposure to a borrowed drawing, without cloning its content.
    /// Checks Element ownership and the selected reference; use validate() at
    /// transaction boundaries to check all tracks and external resources.
    pub fn resolve_frame(&self, track: &ExposureTrack, frame: u64) -> Result<ResolvedDrawing<'_>, DrawingError> {
        if track.element() != self.id { return Err(ExposureError::WrongElement.into()); }
        Ok(match track.sample_frame(frame)? {
            ExposureSample::Gap => ResolvedDrawing::Gap,
            ExposureSample::Blank(id) => ResolvedDrawing::Blank(id),
            ExposureSample::Drawing { exposure, drawing } => ResolvedDrawing::Drawing {
                exposure, drawing: self.drawing(drawing).ok_or(DrawingError::MissingDrawing)?,
            },
        })
    }
}
fn geometry_ids(art: &ArtLayers) -> impl Iterator<Item = GeometryId> + '_ {
    art.layers().iter().flat_map(|layer| layer.content()).filter_map(|content| match *content {
        ArtContent::Geometry(id) => Some(id), ArtContent::Raster(_) => None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::art_layers::ArtLayerKind::*;
    use flush_animation::{Exposure, ExposureGrid};
    use flush_types::{EntityId, TrackId};
    fn d(n:u128)->DrawingId { DrawingId::from_u128(n).unwrap() }
    fn g(n:u128)->GeometryId { GeometryId::from_u128(n).unwrap() }
    fn a(n:u128)->AssetId { AssetId::from_u128(n).unwrap() }
    fn element(n:u128)->Element { Element::new(ElementId::from_u128(n).unwrap(), "Boca".into()).unwrap() }
    fn track(e:&Element,n:u128)->ExposureTrack { ExposureTrack::new(TrackId::from_u128(n).unwrap(),EntityId::from_u128(n).unwrap(),e.id(),ExposureGrid::new(24,24,1).unwrap()) }
    fn exposure(n:u128,start:u64,end:u64,content:ExposureContent)->Exposure { Exposure{id:ExposureId::from_u128(n).unwrap(),start,end,content} }
    fn resources<'a>(gs:&'a BTreeSet<GeometryId>,rs:&'a BTreeSet<AssetId>)->DrawingResources<'a> { DrawingResources{geometries:gs,raster_assets:rs} }
    #[test]
    fn catalog_create_rename_and_retire() {
        let mut e=element(1); e.create(d(1),"A".into()).unwrap(); e.rename_drawing(d(1),"B".into()).unwrap();
        assert_eq!(e.drawing(d(1)).unwrap().name(),"B"); assert!(e.scope().drawings.contains(&d(1)));
        let before=e.clone(); assert_eq!(e.create(d(1),"C".into()),Err(DrawingError::DuplicateIdentity));
        assert_eq!(e.rename_drawing(d(1),"  ".into()),Err(DrawingError::InvalidName)); assert_eq!(e,before);
        e.remove(d(1),&[]).unwrap(); assert!(!e.scope().drawings.contains(&d(1)));
        assert_eq!(e.create(d(1),"C".into()),Err(DrawingError::DuplicateIdentity));
    }
    #[test]
    fn shared_tracks_resolve_same_drawing_and_rename() {
        let mut e=element(1); e.create(d(1),"A".into()).unwrap(); let (mut t,mut u)=(track(&e,1),track(&e,2));
        t.insert(exposure(1,0,4,ExposureContent::Drawing(d(1))),e.scope()).unwrap();
        u.insert(exposure(2,2,6,ExposureContent::Drawing(d(1))),e.scope()).unwrap();
        e.rename_drawing(d(1),"Nuevo".into()).unwrap();
        let ResolvedDrawing::Drawing{drawing:x,..}=e.resolve_frame(&t,3).unwrap() else {panic!("drawing")};
        let ResolvedDrawing::Drawing{drawing:y,..}=e.resolve_frame(&u,3).unwrap() else {panic!("drawing")};
        assert!(std::ptr::eq(x,y)); assert_eq!(x.name(),"Nuevo");
    }
    #[test]
    fn resolves_blank_gap_and_wrong_element() {
        let e=element(1); let mut t=track(&e,1); let other=element(2);
        let blank=exposure(1,2,4,ExposureContent::Blank); t.insert(blank,e.scope()).unwrap();
        assert_eq!(e.resolve_frame(&t,0),Ok(ResolvedDrawing::Gap));
        assert_eq!(e.resolve_frame(&t,2),Ok(ResolvedDrawing::Blank(blank.id)));
        assert_eq!(other.resolve_frame(&t,2),Err(DrawingError::Exposure(ExposureError::WrongElement)));
        assert_eq!(e.resolve_frame(&t,24),Err(DrawingError::Exposure(ExposureError::OutsideComposition)));
    }
    #[test]
    fn surfaces_validate_resource_existence_and_unique_geometry() {
        let mut e=element(1); e.create(d(1),"A".into()).unwrap(); e.create(d(2),"B".into()).unwrap();
        let gs=[g(1)].into_iter().collect(); let rs=BTreeSet::new(); let r=resources(&gs,&rs);
        let mut art=ArtLayers::default(); art.insert(LineArt,ArtContent::Geometry(g(1))).unwrap();
        e.replace_art_layers(d(1),art.clone(),r).unwrap(); let before=e.clone();
        assert_eq!(e.replace_art_layers(d(2),art.clone(),r),Err(DrawingError::GeometryAlreadyOwned));
        art.insert(ColorArt,ArtContent::Raster(a(1))).unwrap();
        assert_eq!(e.replace_art_layers(d(1),art,r),Err(DrawingError::MissingRaster)); assert_eq!(e,before);
        assert_eq!(e.validate(resources(&BTreeSet::new(),&rs),&[]),Err(DrawingError::MissingGeometry));
    }
    #[test]
    fn duplicate_preserves_surface_order_flags_and_distinct_geometry() {
        let mut e=element(1); e.create(d(1),"A".into()).unwrap();
        let gs=[g(1),g(2)].into_iter().collect(); let rs=[a(1)].into_iter().collect(); let r=resources(&gs,&rs);
        let mut art=ArtLayers::default(); art.insert(LineArt,ArtContent::Geometry(g(1))).unwrap();
        art.insert(Underlay,ArtContent::Raster(a(1))).unwrap(); art.reorder([Underlay,LineArt,ColorArt,Overlay]).unwrap();
        art.set_locked(LineArt,true); art.set_visible(Underlay,false); art.set_active(ColorArt);
        e.replace_art_layers(d(1),art.clone(),r).unwrap();
        e.duplicate(d(1),d(2),"B".into(),&[(g(1),g(2))].into_iter().collect(),r).unwrap();
        let copy=e.drawing(d(2)).unwrap().art_layers(); assert_eq!(copy.layer(LineArt).content(),&[ArtContent::Geometry(g(2))]);
        assert!(copy.layer(LineArt).locked()); assert!(!copy.layer(Underlay).visible()); assert_eq!(copy.active(),ColorArt);
        assert_eq!(copy.layer(Underlay).content(),&[ArtContent::Raster(a(1))]); assert_eq!(copy.layers()[1].kind(),LineArt);
        assert_eq!(e.drawing(d(1)).unwrap().art_layers(),&art); assert_eq!(e.validate(r,&[]),Ok(()));
    }
    #[test]
    fn invalid_duplicate_mapping_is_atomic() {
        let mut e=element(1); e.create(d(1),"A".into()).unwrap(); e.create(d(2),"B".into()).unwrap();
        let gs=[g(1),g(2)].into_iter().collect(); let rs=BTreeSet::new(); let r=resources(&gs,&rs);
        for n in [1,2] {let mut art=ArtLayers::default(); art.insert(LineArt,ArtContent::Geometry(g(n))).unwrap(); e.replace_art_layers(d(n),art,r).unwrap();}
        let before=e.clone();
        assert_eq!(e.duplicate(d(1),d(3),"C".into(),&BTreeMap::new(),r),Err(DrawingError::InvalidRemap));
        assert_eq!(e.duplicate(d(1),d(3),"C".into(),&[(g(1),g(1))].into_iter().collect(),r),Err(DrawingError::InvalidRemap));
        assert_eq!(e.duplicate(d(1),d(3),"C".into(),&[(g(1),g(2))].into_iter().collect(),r),Err(DrawingError::GeometryAlreadyOwned));
        assert_eq!(e.duplicate(d(1),d(3),"C".into(),&[(g(1),g(3))].into_iter().collect(),r),Err(DrawingError::MissingGeometry)); assert_eq!(e,before);
    }
    #[test]
    fn deletion_rejects_shared_exposures_then_allows_explicit_blank() {
        let mut e=element(1); e.create(d(1),"A".into()).unwrap(); let (mut t,mut u)=(track(&e,1),track(&e,2));
        let x=exposure(1,0,4,ExposureContent::Drawing(d(1))); let y=exposure(2,0,4,ExposureContent::Drawing(d(1)));
        t.insert(x,e.scope()).unwrap(); u.insert(y,e.scope()).unwrap(); let before=e.clone();
        t.set_content(x.id,ExposureContent::Blank,e.scope()).unwrap();
        assert_eq!(e.remove(d(1),&[t.clone(),u.clone()]),Err(DrawingError::ReferencedDrawing)); assert_eq!(e,before);
        u.remove(y.id).unwrap(); e.remove(d(1),&[t.clone(),u.clone()]).unwrap();
        assert_eq!(e.resolve_frame(&t,0),Ok(ResolvedDrawing::Blank(x.id))); assert_eq!(e.resolve_frame(&u,0),Ok(ResolvedDrawing::Gap));
    }
    #[test]
    fn stale_reference_detected_and_local_budget() {
        let mut e=element(1); e.create(d(1),"A".into()).unwrap(); let mut t=track(&e,1);
        t.insert(exposure(1,0,4,ExposureContent::Drawing(d(1))),e.scope()).unwrap();
        // Simulate an incomplete owner track list, which is not supported.
        e.remove(d(1),&[]).unwrap(); assert_eq!(e.resolve_frame(&t,0),Err(DrawingError::MissingDrawing));
        let gs=BTreeSet::new(); let rs=BTreeSet::new(); assert_eq!(e.validate(resources(&gs,&rs),&[t]),Err(DrawingError::Exposure(ExposureError::MissingDrawing)));
        for n in 2..=MAX_DRAWING_IDENTITIES {e.create(d(n as u128),"A".into()).unwrap();}
        assert_eq!(e.create(d(9000),"B".into()),Err(DrawingError::BudgetExceeded));
    }
}
