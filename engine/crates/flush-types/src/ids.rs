//! Persistent identifiers are 128-bit opaque values, not runtime indexes.
use std::{fmt, str::FromStr};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IdError { InvalidHex, Nil, InvalidName }
impl fmt::Display for IdError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { write!(f, "invalid identifier: {self:?}") }
}
impl std::error::Error for IdError {}

macro_rules! persistent_ids {
    ($($name:ident),+ $(,)?) => {$(
        #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
        pub struct $name(u128);
        impl $name {
            /// The allocator/document must guarantee uniqueness and non-reuse.
            pub fn from_u128(value: u128) -> Result<Self, IdError> {
                if value == 0 { Err(IdError::Nil) } else { Ok(Self(value)) }
            }
            pub fn as_u128(self) -> u128 { self.0 }
        }
        impl fmt::Display for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { write!(f, "{:032x}", self.0) }
        }
        #[cfg(feature = "serde")]
        impl serde::Serialize for $name {
            fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok,S::Error> { serializer.serialize_str(&self.to_string()) }
        }
        #[cfg(feature = "serde")]
        impl<'de> serde::Deserialize<'de> for $name {
            fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self,D::Error> {
                let s = <String as serde::Deserialize>::deserialize(deserializer)?;
                s.parse().map_err(serde::de::Error::custom)
            }
        }
        impl FromStr for $name {
            type Err = IdError;
            fn from_str(s: &str) -> Result<Self, IdError> {
                if s.len() != 32 || !s.bytes().all(|c| c.is_ascii_hexdigit()) { return Err(IdError::InvalidHex); }
                Self::from_u128(u128::from_str_radix(s, 16).map_err(|_| IdError::InvalidHex)?)
            }
        }
    )+};
}
persistent_ids!(ProjectId, CompositionId, LayerId, EntityId, InstanceId, AssetId, ElementId,
    DrawingId, ArtLayerId, SymbolId, TrackId, KeyframeId, ExposureId, VertexId, SegmentId,
    RegionId, NodeId, BoneId, GeometryId, SwatchId);

macro_rules! named_id {
    ($name:ident) => {
        #[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
        pub struct $name(String);
        impl $name {
            pub fn new(value: impl Into<String>) -> Result<Self, IdError> {
                let value = value.into();
                if value.is_empty() || value.len() > 256 || !value.split('.').all(|part| {
                    let mut bytes = part.bytes();
                    matches!(bytes.next(), Some(b'a'..=b'z' | b'A'..=b'Z' | b'_')) &&
                    bytes.all(|c| c.is_ascii_alphanumeric() || c == b'_' || c == b'-')
                }) { return Err(IdError::InvalidName); }
                Ok(Self(value))
            }
            pub fn as_str(&self) -> &str { &self.0 }
        }
        #[cfg(feature = "serde")]
        impl serde::Serialize for $name {
            fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok,S::Error> { serializer.serialize_str(self.as_str()) }
        }
        #[cfg(feature = "serde")]
        impl<'de> serde::Deserialize<'de> for $name {
            fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self,D::Error> {
                let s = <String as serde::Deserialize>::deserialize(deserializer)?;
                Self::new(s).map_err(serde::de::Error::custom)
            }
        }
        impl fmt::Display for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { f.write_str(self.as_str()) }
        }
    };
}
named_id!(ComponentTypeId);
named_id!(PropertyId);

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct EntityAddress {
    pub root: CompositionId,
    pub instance_path: Vec<InstanceId>,
    pub entity: EntityId,
}
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct PropertyAddress {
    pub target: EntityAddress,
    pub component: ComponentTypeId,
    pub property: PropertyId,
}
/// Transient handle, not a persistent identifier. Allocation and generation checks
/// belong to the arena which owns the handle (future document/evaluation modules).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct RuntimeHandle { pub slot: u32, pub generation: u32 }

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn lossless_hex_roundtrip() {
        let id = EntityId::from_u128(u128::MAX).unwrap();
        assert_eq!(id.to_string(), "ffffffffffffffffffffffffffffffff");
        assert_eq!(id.to_string().parse::<EntityId>().unwrap(), id);
        assert_eq!("ABCDEF00000000000000000000000001".parse::<EntityId>().unwrap().to_string(), "abcdef00000000000000000000000001");
    }
    #[test] fn invalid_ids() {
        for s in ["", "1", "00000000000000000000000000000000", "g0000000000000000000000000000000"] { assert!(s.parse::<EntityId>().is_err()); }
        assert!(EntityId::from_u128(0).is_err());
    }
    #[test] fn instance_identity() {
        let a = EntityAddress { root: CompositionId::from_u128(1).unwrap(), instance_path: vec![InstanceId::from_u128(7).unwrap()], entity: EntityId::from_u128(2).unwrap() };
        let mut b = a.clone(); b.instance_path[0] = InstanceId::from_u128(8).unwrap();
        assert_ne!(a, b); assert_eq!(a.entity, b.entity);
    }
    #[test] fn named_ids_are_stable() {
        assert_eq!(PropertyId::new("vector.rectangle.width").unwrap().as_str(), "vector.rectangle.width");
        for s in ["", "a..b", "a b", "a.", "1a", "a/b"] { assert!(PropertyId::new(s).is_err()); }
    }
}
