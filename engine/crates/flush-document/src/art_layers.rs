//! V04 experimental per-drawing art surfaces. Independent of scene Layer.
//! Not yet embedded in ProjectSnapshot: references must be resolved by the
//! future drawing owner before committing HIE-012 or rendering content.
use flush_types::{AssetId,GeometryId};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Debug,Clone,Copy,PartialEq,Eq,PartialOrd,Ord)]
pub enum ArtLayerKind { Underlay, ColorArt, LineArt, Overlay }
use ArtLayerKind::*;
#[derive(Debug,Clone,Copy,PartialEq,Eq,PartialOrd,Ord)]
pub enum ArtContent { Geometry(GeometryId), Raster(AssetId) }
#[derive(Debug,Clone,PartialEq,Eq)]
pub enum ArtLayerError { Locked, Hidden, DuplicateContent, MissingContent, InvalidOrder, BudgetExceeded }
#[derive(Debug,Clone,PartialEq,Eq)]
pub struct ArtLayer { kind:ArtLayerKind, visible:bool, locked:bool, content:Vec<ArtContent> }
impl ArtLayer {
    pub fn kind(&self)->ArtLayerKind { self.kind }
    pub fn visible(&self)->bool { self.visible }
    pub fn locked(&self)->bool { self.locked }
    pub fn content(&self)->&[ArtContent] { &self.content }
    fn new(kind:ArtLayerKind)->Self { Self{kind,visible:true,locked:false,content:vec![]} }
}
#[derive(Debug,Clone,PartialEq,Eq)]
pub struct ArtLayers { layers:[ArtLayer;4], active:ArtLayerKind, fill_reference:ArtLayerKind }
pub const MAX_ART_CONTENT:usize=100_000;
impl Default for ArtLayers {
    fn default()->Self {Self{layers:[Underlay,ColorArt,LineArt,Overlay].map(ArtLayer::new),active:LineArt,fill_reference:LineArt}}
}
impl ArtLayers {
    pub fn layers(&self)->&[ArtLayer;4] { &self.layers }
    pub fn active(&self)->ArtLayerKind { self.active }
    pub fn fill_reference(&self)->ArtLayerKind { self.fill_reference }
    pub fn layer(&self,kind:ArtLayerKind)->&ArtLayer { self.layers.iter().find(|l|l.kind==kind).expect("four unique kinds") }
    fn layer_mut(&mut self,kind:ArtLayerKind)->&mut ArtLayer { self.layers.iter_mut().find(|l|l.kind==kind).expect("four unique kinds") }
    pub fn set_active(&mut self,kind:ArtLayerKind) { self.active=kind; }
    pub fn set_visible(&mut self,kind:ArtLayerKind,visible:bool) { self.layer_mut(kind).visible=visible; }
    pub fn set_locked(&mut self,kind:ArtLayerKind,locked:bool) { self.layer_mut(kind).locked=locked; }
    pub fn set_fill_reference(&mut self,kind:ArtLayerKind) { self.fill_reference=kind; }
    pub fn fill_reference_available(&self)->bool { self.layer(self.fill_reference).visible }
    pub fn editable(&self,kind:ArtLayerKind)->Result<(),ArtLayerError> {
        let l=self.layer(kind); if l.locked{return Err(ArtLayerError::Locked)} if !l.visible{return Err(ArtLayerError::Hidden)} Ok(())
    }
    /// Fixed auxiliary extremes; Line and Color can exchange order explicitly.
    pub fn reorder(&mut self,order:[ArtLayerKind;4])->Result<(),ArtLayerError> {
        if order[0]!=Underlay||order[3]!=Overlay||!matches!((order[1],order[2]),(LineArt,ColorArt)|(ColorArt,LineArt)){return Err(ArtLayerError::InvalidOrder)}
        if order[1]!=self.layers[1].kind {self.editable(LineArt)?;self.editable(ColorArt)?;self.layers.swap(1,2);} Ok(())
    }
    pub fn owner(&self,content:ArtContent)->Option<ArtLayerKind> { self.layers.iter().find(|l|l.content.contains(&content)).map(|l|l.kind) }
    /// Reference only: external owner validates existence and allocates identity.
    pub fn insert(&mut self,kind:ArtLayerKind,content:ArtContent)->Result<(),ArtLayerError> {
        self.editable(kind)?;if self.owner(content).is_some(){return Err(ArtLayerError::DuplicateContent)}
        if self.layers.iter().map(|l|l.content.len()).sum::<usize>()>=MAX_ART_CONTENT{return Err(ArtLayerError::BudgetExceeded)}
        self.layer_mut(kind).content.push(content);Ok(())
    }
    pub fn remove(&mut self,content:ArtContent)->Result<(),ArtLayerError> {
        let source=self.owner(content).ok_or(ArtLayerError::MissingContent)?;self.editable(source)?;self.layer_mut(source).content.retain(|c|*c!=content);Ok(())
    }
    /// Check both sides before changing membership. Preserve the reference ID.
    pub fn move_content(&mut self,content:ArtContent,dest:ArtLayerKind)->Result<(),ArtLayerError> {
        let source=self.owner(content).ok_or(ArtLayerError::MissingContent)?;self.editable(source)?;self.editable(dest)?;
        if source!=dest {self.layer_mut(source).content.retain(|c|*c!=content);self.layer_mut(dest).content.push(content);}Ok(())
    }
    /// Owner-level duplication: copy metadata/order even for locked surfaces,
    /// and replace every geometry reference. Source is never mutated.
    pub(crate) fn remap_geometry(&self, ids: &BTreeMap<GeometryId, GeometryId>) -> Option<Self> {
        let mut copy = self.clone();
        for layer in &mut copy.layers {
            for content in &mut layer.content {
                if let ArtContent::Geometry(id) = content { *id = *ids.get(id)?; }
            }
        }
        Some(copy)
    }
    pub fn validate(&self)->Result<(),ArtLayerError> {
        let order=self.layers.each_ref().map(|l|l.kind);
        if order[0]!=Underlay||order[3]!=Overlay||!matches!((order[1],order[2]),(LineArt,ColorArt)|(ColorArt,LineArt)){return Err(ArtLayerError::InvalidOrder)}
        let mut seen=BTreeSet::new();for l in &self.layers {for c in &l.content {if !seen.insert(*c){return Err(ArtLayerError::DuplicateContent)}if seen.len()>MAX_ART_CONTENT{return Err(ArtLayerError::BudgetExceeded)}}}Ok(())
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn geom(id:u128)->ArtContent{ArtContent::Geometry(GeometryId::from_u128(id).unwrap())}
    #[test] fn art_defaults_and_independent_selection(){let mut a=ArtLayers::default();assert_eq!(a.layers().each_ref().map(|l|l.kind()),[Underlay,ColorArt,LineArt,Overlay]);assert_eq!(a.active(),LineArt);a.set_active(ColorArt);assert_eq!(a.fill_reference(),LineArt);assert!(a.validate().is_ok());}
    #[test] fn art_unique_membership_and_move(){let mut a=ArtLayers::default();let g=geom(1);a.insert(LineArt,g).unwrap();let old=a.clone();assert_eq!(a.insert(ColorArt,g),Err(ArtLayerError::DuplicateContent));assert_eq!(a,old);a.move_content(g,ColorArt).unwrap();assert_eq!(a.owner(g),Some(ColorArt));assert!(a.layer(LineArt).content().is_empty());a.remove(g).unwrap();assert_eq!(a.owner(g),None);assert!(a.validate().is_ok());}
    #[test] fn art_locks_reject_without_mutation(){let mut a=ArtLayers::default();let g=geom(1);a.insert(LineArt,g).unwrap();a.set_locked(ColorArt,true);let old=a.clone();assert_eq!(a.move_content(g,ColorArt),Err(ArtLayerError::Locked));assert_eq!(a,old);a.set_visible(LineArt,false);let old=a.clone();assert_eq!(a.remove(g),Err(ArtLayerError::Hidden));assert_eq!(a,old);}
    #[test] fn art_reference_readable_when_locked(){let mut a=ArtLayers::default();a.set_locked(LineArt,true);assert!(a.fill_reference_available());a.set_visible(LineArt,false);assert!(!a.fill_reference_available());a.set_fill_reference(Underlay);assert!(a.fill_reference_available());}
    #[test] fn art_order_preserves_membership_and_rejects_invalid(){let mut a=ArtLayers::default();let g=geom(1);a.insert(LineArt,g).unwrap();a.reorder([Underlay,LineArt,ColorArt,Overlay]).unwrap();assert_eq!(a.owner(g),Some(LineArt));let old=a.clone();assert_eq!(a.reorder([Overlay,LineArt,ColorArt,Underlay]),Err(ArtLayerError::InvalidOrder));assert_eq!(a,old);a.set_locked(ColorArt,true);let old=a.clone();assert_eq!(a.reorder([Underlay,ColorArt,LineArt,Overlay]),Err(ArtLayerError::Locked));assert_eq!(a,old);}
}
