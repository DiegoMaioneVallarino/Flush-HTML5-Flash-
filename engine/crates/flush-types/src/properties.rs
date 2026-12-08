//! V01 typed values and property schema. No evaluator or document mutation here.
use crate::{AssetId, EntityAddress};

#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Vec2 { pub x: f64, pub y: f64 }
impl Vec2 {
    pub const ZERO: Self = Self::new(0.0, 0.0);
    pub const ONE: Self = Self::new(1.0, 1.0);
    pub const fn new(x: f64, y: f64) -> Self { Self { x, y } }
    pub fn is_finite(self) -> bool { self.x.is_finite() && self.y.is_finite() }
}
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Color { pub r: f64, pub g: f64, pub b: f64, pub a: f64 }
impl Color {
    pub const BLACK: Self = Self { r: 0.0, g: 0.0, b: 0.0, a: 1.0 };
    pub fn is_valid(self) -> bool { [self.r,self.g,self.b,self.a].iter().all(|v| (0.0..=1.0).contains(v)) }
}
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Paint { None, Solid(Color), Gradient(GradientSpec) }
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GradientKind { Linear, Radial }
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GradientSpread { Pad, Repeat, Reflect }
/// Coordinates in normalized object bounds; radial end defines radius in that space.
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(deny_unknown_fields))]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GradientSpec { pub kind:GradientKind, pub start:Vec2, pub end:Vec2, pub colors:[Color;2], pub spread:GradientSpread }
impl GradientSpec { pub fn is_valid(self)->bool { [self.start.x,self.start.y,self.end.x,self.end.y].iter().all(|v|(-4. ..=5.).contains(v)) && (self.end.x-self.start.x).hypot(self.end.y-self.start.y)>=1e-6 && self.colors.iter().all(|c|c.is_valid()) } }
impl Paint { pub fn is_valid(self) -> bool { match self { Self::None => true, Self::Solid(c) => c.is_valid(), Self::Gradient(g) => g.is_valid() } } }
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LineCap { Butt, Round, Square }
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LineJoin { Miter, Round, Bevel }
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct StrokeSpec { pub paint: Paint, pub width: f64, pub cap: LineCap, pub join: LineJoin }
impl StrokeSpec { pub fn is_valid(self) -> bool { !matches!(self.paint,Paint::Gradient(_)) && self.paint.is_valid() && self.width.is_finite() && self.width >= 0.0 } }
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BlendMode { Normal, Multiply, Screen, Add }
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PropertyKind { Scalar, Boolean, Enum, String, Color, Vec2, Vec3, Vec4, Angle, Matrix, AssetRef, EntityRef, Paint, Stroke, BlendMode, Bounds }
#[derive(Debug, Clone, PartialEq)]
pub enum PropertyValue {
    Scalar(f64), Boolean(bool), Enum(String), String(String), Color(Color), Vec2(Vec2), Vec3([f64;3]), Vec4([f64;4]), Angle(f64), Matrix([f64;6]), AssetRef(AssetId), EntityRef(EntityAddress), Paint(Paint), Stroke(StrokeSpec), BlendMode(BlendMode), Bounds { min: Vec2, max: Vec2 },
}
impl PropertyValue {
    pub fn kind(&self) -> PropertyKind { use PropertyValue::*; match self {
        Scalar(_) => PropertyKind::Scalar, Boolean(_) => PropertyKind::Boolean, Enum(_) => PropertyKind::Enum, String(_) => PropertyKind::String, Color(_) => PropertyKind::Color, Vec2(_) => PropertyKind::Vec2, Vec3(_) => PropertyKind::Vec3, Vec4(_) => PropertyKind::Vec4, Angle(_) => PropertyKind::Angle, Matrix(_) => PropertyKind::Matrix, AssetRef(_) => PropertyKind::AssetRef, EntityRef(_) => PropertyKind::EntityRef, Paint(_) => PropertyKind::Paint, Stroke(_) => PropertyKind::Stroke, BlendMode(_) => PropertyKind::BlendMode, Bounds { .. } => PropertyKind::Bounds,
    }}
    pub fn is_valid(&self) -> bool { use PropertyValue::*; match self {
        Scalar(v) | Angle(v) => v.is_finite(), Vec2(v) => v.is_finite(), Vec3(v) => v.iter().all(|n| n.is_finite()), Vec4(v) => v.iter().all(|n| n.is_finite()), Matrix(v) => v.iter().all(|n| n.is_finite()), Color(v) => v.is_valid(), Paint(v) => v.is_valid(), Stroke(v) => v.is_valid(), Bounds { min,max } => min.is_finite() && max.is_finite() && min.x <= max.x && min.y <= max.y, _ => true,
    }}
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Unit { None, Logical, Local, Ratio, Radians }
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Invalidation { WorldBounds, Geometry, Material, GeometryMaterial, Composition, Derived }
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Interpolation { Step, Linear, Bezier }
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CombineMode { Replace, Add, Multiply, Blend }
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PropertySource { Constant, Track, Override, Connection, Expression, Controller, Constraint, Derived }
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum NumericRange { Unbounded, Closed(f64,f64), Positive, NonNegative }
impl NumericRange {
    fn admits(self, v: f64) -> bool { v.is_finite() && match self { Self::Unbounded => true, Self::Closed(a,b) => (a..=b).contains(&v), Self::Positive => v > 0.0, Self::NonNegative => v >= 0.0 } }
}
#[derive(Debug, Clone, PartialEq)]
pub struct PropertySpec {
    pub id: &'static str,
    pub component: &'static str,
    pub kind: PropertyKind,
    /// None means required at creation or computed, not an implicit zero.
    pub default: Option<PropertyValue>,
    pub unit: Unit,
    pub range: NumericRange,
    pub ui_precision: u8,
    pub editable: bool,
    pub animatable: bool,
    pub connectable: bool,
    pub interpolation: &'static [Interpolation],
    pub combine_modes: &'static [CombineMode],
    pub invalidation: Invalidation,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PropertyError { ReadOnly, WrongKind, InvalidValue, OutOfRange }
impl PropertySpec {
    pub fn validate_value(&self, value: &PropertyValue) -> Result<(), PropertyError> {
        if value.kind() != self.kind { return Err(PropertyError::WrongKind); }
        if !value.is_valid() { return Err(PropertyError::InvalidValue); }
        let ok = match value {
            PropertyValue::Scalar(n) | PropertyValue::Angle(n) => self.range.admits(*n),
            PropertyValue::Vec2(v) => self.range.admits(v.x) && self.range.admits(v.y),
            PropertyValue::Vec3(v) => v.iter().all(|n| self.range.admits(*n)),
            PropertyValue::Vec4(v) => v.iter().all(|n| self.range.admits(*n)),
            _ => true,
        };
        if ok { Ok(()) } else { Err(PropertyError::OutOfRange) }
    }
    pub fn validate_edit(&self, value: &PropertyValue) -> Result<(), PropertyError> {
        if !self.editable { return Err(PropertyError::ReadOnly); }
        self.validate_value(value)
    }
}
const CONTINUOUS: &[Interpolation] = &[Interpolation::Step, Interpolation::Linear, Interpolation::Bezier];
const DISCRETE: &[Interpolation] = &[Interpolation::Step];
const NUMERIC: &[CombineMode] = &[CombineMode::Replace, CombineMode::Add, CombineMode::Multiply, CombineMode::Blend];
const REPLACE: &[CombineMode] = &[CombineMode::Replace];
/// Initial native schema, not the full plugin registry. Interpolation and source
/// flags describe future capabilities; no runtime interpolation is implied.
pub fn v01_properties() -> Vec<PropertySpec> {
    use Invalidation::*; use NumericRange::*; use Unit::*;
    fn spec(id: &'static str, component: &'static str, kind: PropertyKind, default: Option<PropertyValue>, unit: Unit, range: NumericRange, invalidation: Invalidation, continuous: bool) -> PropertySpec {
        PropertySpec { id, component, kind, default, unit, range, ui_precision: 3, editable: true, animatable: true, connectable: true, interpolation: if continuous { CONTINUOUS } else { DISCRETE }, combine_modes: if continuous { NUMERIC } else { REPLACE }, invalidation }
    }
    use PropertyValue as V; use PropertyKind as K;
    let mut out = vec![
        spec("transform.position", "transform", K::Vec2, Some(V::Vec2(Vec2::ZERO)), Logical, Unbounded, WorldBounds, true),
        spec("transform.depth", "transform", K::Scalar, Some(V::Scalar(0.0)), Logical, Unbounded, Composition, true),
        spec("transform.rotation", "transform", K::Angle, Some(V::Angle(0.0)), Radians, Unbounded, WorldBounds, true),
        spec("transform.scale", "transform", K::Vec2, Some(V::Vec2(Vec2::ONE)), Ratio, Unbounded, WorldBounds, true),
        spec("transform.skew", "transform", K::Vec2, Some(V::Vec2(Vec2::ZERO)), Radians, Unbounded, WorldBounds, true),
        spec("transform.pivot", "transform", K::Vec2, Some(V::Vec2(Vec2::ZERO)), Local, Unbounded, WorldBounds, true),
        spec("vector.rectangle.width", "vector", K::Scalar, Option::None, Logical, Positive, Geometry, true),
        spec("vector.rectangle.height", "vector", K::Scalar, Option::None, Logical, Positive, Geometry, true),
        spec("vector.rectangle.radii", "vector", K::Vec4, Some(V::Vec4([0.0;4])), Logical, NonNegative, Geometry, true),
        spec("appearance.fill", "appearance", K::Paint, Some(V::Paint(Paint::None)), Unit::None, Unbounded, Material, false),
        spec("appearance.stroke", "appearance", K::Stroke, Some(V::Stroke(StrokeSpec { paint: Paint::None, width: 0.0, cap: LineCap::Butt, join: LineJoin::Miter })), Logical, Unbounded, GeometryMaterial, false),
        spec("appearance.opacity", "appearance", K::Scalar, Some(V::Scalar(1.0)), Ratio, Closed(0.0,1.0), Composition, true),
        spec("appearance.blendMode", "appearance", K::BlendMode, Some(V::BlendMode(BlendMode::Normal)), Unit::None, Unbounded, Composition, false),
        spec("appearance.visible", "appearance", K::Boolean, Some(V::Boolean(true)), Unit::None, Unbounded, Composition, false),
    ];
    out.push(PropertySpec { id: "bounds.world", component: "bounds", kind: K::Bounds, default: Option::None, unit: Logical, range: Unbounded, ui_precision: 3, editable: false, animatable: false, connectable: false, interpolation: &[], combine_modes: &[], invalidation: Derived });
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn all_defaults_valid_unique() {
        let mut ids = std::collections::HashSet::new();
        for p in v01_properties() { assert!(ids.insert(p.id)); if let Some(v) = &p.default { assert_eq!(p.validate_value(v), Ok(())); } }
        assert_eq!(ids.len(), 15);
    }
    #[test] fn property_validation() {
        let list = v01_properties();
        let p = |id| list.iter().find(|p| p.id == id).unwrap();
        assert_eq!(p("appearance.opacity").validate_edit(&PropertyValue::Scalar(1.1)), Err(PropertyError::OutOfRange));
        assert_eq!(p("appearance.opacity").validate_edit(&PropertyValue::Scalar(f64::NAN)), Err(PropertyError::InvalidValue));
        assert_eq!(p("appearance.opacity").validate_edit(&PropertyValue::Boolean(true)), Err(PropertyError::WrongKind));
        assert_eq!(p("vector.rectangle.width").validate_edit(&PropertyValue::Scalar(0.0)), Err(PropertyError::OutOfRange));
        assert_eq!(p("bounds.world").validate_edit(&PropertyValue::Bounds { min: Vec2::ZERO,max: Vec2::ONE }), Err(PropertyError::ReadOnly));
        assert_eq!(p("transform.scale").validate_edit(&PropertyValue::Vec2(Vec2::new(-1.0,2.0))), Ok(()));
    }
}
