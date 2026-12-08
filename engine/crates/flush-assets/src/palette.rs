//! Experimental palette domain. Links are resolved on demand, not copied RGBA.
//! The caller owns palette scope, reference enumeration and transaction/persistence.
use std::collections::{BTreeMap, BTreeSet};
use flush_types::{Color, SwatchId};

pub const MAX_SWATCH_IDS: usize = 4096;
#[derive(Debug, Clone, PartialEq)]
pub struct Swatch { pub id: SwatchId, pub name: String, pub color: Color }
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ColorSource { Direct(Color), Linked(SwatchId) }
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PaletteError { InvalidName, InvalidColor, DuplicateId, MissingId, Referenced, BudgetExceeded }
#[derive(Debug, Clone, PartialEq)]
pub struct Palette {
    name: String,
    swatches: BTreeMap<SwatchId, Swatch>,
    // IDs may not be reused after deletion during this palette's lifetime.
    retired: BTreeSet<SwatchId>,
}
fn check_name(name: &str) -> Result<(), PaletteError> {
    if name.trim().is_empty() || name.len() > 1024 || name.contains('\0') { Err(PaletteError::InvalidName) } else { Ok(()) }
}
fn check_color(color: Color) -> Result<(), PaletteError> {
    if color.is_valid() { Ok(()) } else { Err(PaletteError::InvalidColor) }
}
impl Palette {
    pub fn new(name: String) -> Result<Self, PaletteError> {
        check_name(&name)?;
        Ok(Self { name, swatches: BTreeMap::new(), retired: BTreeSet::new() })
    }
    pub fn name(&self) -> &str { &self.name }
    pub fn swatches(&self) -> &BTreeMap<SwatchId, Swatch> { &self.swatches }
    pub fn rename(&mut self, name: String) -> Result<(), PaletteError> {
        check_name(&name)?; self.name = name; Ok(())
    }
    pub fn insert(&mut self, swatch: Swatch) -> Result<(), PaletteError> {
        check_name(&swatch.name)?; check_color(swatch.color)?;
        if self.swatches.contains_key(&swatch.id) || self.retired.contains(&swatch.id) { return Err(PaletteError::DuplicateId); }
        if self.swatches.len() + self.retired.len() >= MAX_SWATCH_IDS { return Err(PaletteError::BudgetExceeded); }
        self.swatches.insert(swatch.id, swatch); Ok(())
    }
    pub fn edit(&mut self, id: SwatchId, name: String, color: Color) -> Result<(), PaletteError> {
        check_name(&name)?; check_color(color)?;
        let s = self.swatches.get_mut(&id).ok_or(PaletteError::MissingId)?;
        s.name = name; s.color = color; Ok(())
    }
    pub fn resolve(&self, source: ColorSource) -> Result<Color, PaletteError> {
        match source {
            ColorSource::Direct(c) => { check_color(c)?; Ok(c) },
            ColorSource::Linked(id) => self.swatches.get(&id).map(|s|s.color).ok_or(PaletteError::MissingId),
        }
    }
    /// The owner must supply *all* references in this palette's scope. An empty
    /// iterator is only correct if the caller has established no references exist.
    /// This does not discover references in a document or in other palettes.
    pub fn remove(&mut self, id: SwatchId, references: impl IntoIterator<Item = ColorSource>) -> Result<Swatch, PaletteError> {
        if !self.swatches.contains_key(&id) { return Err(PaletteError::MissingId); }
        if references.into_iter().any(|r| matches!(r, ColorSource::Linked(k) if k == id)) { return Err(PaletteError::Referenced); }
        let removed = self.swatches.remove(&id).ok_or(PaletteError::MissingId)?;
        self.retired.insert(id); Ok(removed)
    }
    /// Explicit unlink/bake; the original reference and palette are not mutated.
    pub fn detach(&self, source: ColorSource) -> Result<ColorSource, PaletteError> {
        self.resolve(source).map(ColorSource::Direct)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    const GOLD: Color = Color { r:1., g:0.75, b:0.25, a:1. };
    fn id(n:u128)->SwatchId { SwatchId::from_u128(n).unwrap() }
    fn sample(n:u128)->Swatch { Swatch { id:id(n), name:"Gold".into(), color:GOLD } }
    fn palette()->Palette { let mut p=Palette::new("Test".into()).unwrap(); p.insert(sample(1)).unwrap(); p }
    #[test] fn linked_references_follow_edit_but_detached_color_does_not() {
        let mut p=palette(); let a=ColorSource::Linked(id(1)); let b=a; let frozen=p.detach(a).unwrap();
        p.edit(id(1),"Ink".into(),Color::BLACK).unwrap();
        assert_eq!(p.resolve(a),Ok(Color::BLACK)); assert_eq!(p.resolve(b),Ok(Color::BLACK));
        assert_eq!(p.resolve(frozen),Ok(GOLD)); assert_eq!(p.swatches()[&id(1)].name,"Ink");
    }
    #[test] fn invalid_updates_are_atomic() {
        let mut p=palette(); let before=p.clone();
        assert_eq!(p.edit(id(1)," ".into(),GOLD),Err(PaletteError::InvalidName));
        assert_eq!(p.edit(id(1),"Gold".into(),Color{a:f64::NAN,..GOLD}),Err(PaletteError::InvalidColor));
        assert_eq!(p.insert(sample(1)),Err(PaletteError::DuplicateId));
        assert_eq!(p.rename("".into()),Err(PaletteError::InvalidName)); assert_eq!(p,before);
    }
    #[test] fn referenced_delete_is_refused_and_retired_ids_are_not_reused() {
        let mut p=palette(); let link=ColorSource::Linked(id(1)); let before=p.clone();
        assert_eq!(p.remove(id(1),[link]),Err(PaletteError::Referenced)); assert_eq!(p,before);
        let direct=p.detach(link).unwrap(); assert_eq!(p.remove(id(1),[direct]),Ok(sample(1)));
        assert_eq!(p.resolve(link),Err(PaletteError::MissingId)); assert_eq!(p.resolve(direct),Ok(GOLD));
        assert_eq!(p.insert(sample(1)),Err(PaletteError::DuplicateId));
    }
    #[test] fn total_identity_budget_includes_retired_ids() {
        let mut p=Palette::new("Bounded".into()).unwrap();
        for n in 1..=MAX_SWATCH_IDS as u128 { p.insert(sample(n)).unwrap(); p.remove(id(n),[]).unwrap(); }
        assert!(p.swatches().is_empty()); assert_eq!(p.insert(sample(MAX_SWATCH_IDS as u128+1)),Err(PaletteError::BudgetExceeded));
    }
}
