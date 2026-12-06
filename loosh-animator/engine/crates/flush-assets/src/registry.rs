use std::collections::{BTreeMap, BTreeSet};
use flush_types::AssetId;

#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AssetKind { Image, Audio, Font, Material, Other }
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AssetOrigin { Embedded, External { locator: String } }
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Asset {
    pub id: AssetId,
    pub name: String,
    pub kind: AssetKind,
    /// Declared SHA-256; byte verification belongs to flush-io.
    pub sha256: String,
    pub origin: AssetOrigin,
    pub metadata: BTreeMap<String, String>,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AssetError { InvalidMetadata, Duplicate(AssetId), Missing(AssetId), KeyMismatch }
impl std::fmt::Display for AssetError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { write!(f, "asset error: {self:?}") }
}
impl std::error::Error for AssetError {}
impl Asset {
    pub fn validate(&self) -> Result<(), AssetError> {
        if self.name.trim().is_empty() || self.name.len() > 1024 || self.sha256.len() != 64 || !self.sha256.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b)) || self.metadata.len() > 256 || self.metadata.iter().any(|(k,v)| k.is_empty() || k.len()>256 || v.len()>65536) { return Err(AssetError::InvalidMetadata); }
        if let AssetOrigin::External { locator } = &self.origin {
            if locator.trim().is_empty() || locator.len()>8192 || locator.contains('\0') { return Err(AssetError::InvalidMetadata); }
        }
        Ok(())
    }
}
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize), serde(transparent))]
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct AssetRegistry { entries: BTreeMap<AssetId, Asset> }
impl AssetRegistry {
    pub fn from_entries(entries: BTreeMap<AssetId, Asset>) -> Result<Self,AssetError> {
        for (id,a) in &entries { if *id != a.id { return Err(AssetError::KeyMismatch); } a.validate()?; }
        Ok(Self { entries })
    }
    pub fn validate(&self) -> Result<(),AssetError> { for (id,a) in &self.entries { if *id != a.id { return Err(AssetError::KeyMismatch); } a.validate()?; } Ok(()) }
    pub fn entries(&self) -> &BTreeMap<AssetId, Asset> { &self.entries }
    pub fn insert(&mut self, asset: Asset) -> Result<(),AssetError> {
        asset.validate()?; if self.entries.contains_key(&asset.id) { return Err(AssetError::Duplicate(asset.id)); }
        self.entries.insert(asset.id,asset); Ok(())
    }
    pub fn resolve(&self,id:AssetId) -> Result<&Asset,AssetError> { self.entries.get(&id).ok_or(AssetError::Missing(id)) }
    /// Missing references are distinct from assets whose bytes are unavailable.
    pub fn missing_references(&self, ids: impl IntoIterator<Item=AssetId>) -> BTreeSet<AssetId> {
        ids.into_iter().filter(|id| !self.entries.contains_key(id)).collect()
    }
    /// The caller supplies assets whose bytes were actually resolved and verified.
    pub fn unavailable(&self, verified: &BTreeSet<AssetId>) -> BTreeSet<AssetId> {
        self.entries.keys().filter(|id| !verified.contains(*id)).copied().collect()
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn asset(n:u128)->Asset { Asset { id:AssetId::from_u128(n).unwrap(), name:"Sample".into(), kind:AssetKind::Image, sha256:"a".repeat(64), origin:AssetOrigin::Embedded, metadata:BTreeMap::new() } }
    #[test] fn validate_and_duplicate() { let mut r=AssetRegistry::default(); let a=asset(1);r.insert(a.clone()).unwrap();assert_eq!(r.insert(a.clone()),Err(AssetError::Duplicate(a.id)));let mut b=asset(2);b.sha256="invalid".into();assert_eq!(r.insert(b),Err(AssetError::InvalidMetadata));assert_eq!(r.entries().len(),1); }
    #[test] fn missing_and_unavailable_are_distinct() { let mut r=AssetRegistry::default();let a=asset(1);r.insert(a.clone()).unwrap();let b=asset(2).id;assert_eq!(r.missing_references([a.id,b,b]),BTreeSet::from([b]));assert_eq!(r.unavailable(&BTreeSet::new()),BTreeSet::from([a.id]));assert!(r.unavailable(&BTreeSet::from([a.id])).is_empty()); }
    #[test] fn mismatched_map_key_rejected() { assert_eq!(AssetRegistry::from_entries(BTreeMap::from([(asset(2).id,asset(1))])),Err(AssetError::KeyMismatch)); }
}
