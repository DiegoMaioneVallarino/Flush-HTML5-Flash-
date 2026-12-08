use std::collections::{BTreeMap,BTreeSet};
use flush_math::Transform;
use flush_types::{AssetId,BlendMode,ComponentTypeId,EntityId,LayerId,LineCap,LineJoin,Paint,StrokeSpec,PropertyValue,v01_properties};
use crate::DocumentError;

#[cfg_attr(feature="snapshot-json",derive(serde::Serialize,serde::Deserialize))]
#[derive(Debug,Clone,Copy,PartialEq,Eq)]
pub enum LayerKind { Group, Drawing, Audio, Camera }
#[cfg_attr(feature="snapshot-json",derive(serde::Serialize,serde::Deserialize))]
#[derive(Debug,Clone,PartialEq,Eq)]
pub struct Layer {
    pub id:LayerId,pub name:String,pub kind:LayerKind,
    pub parent_layer:Option<LayerId>,pub ordered_child_layers:Vec<LayerId>,pub ordered_root_entities:Vec<EntityId>,
    pub visible:bool,pub locked:bool,pub solo:bool,
}
impl Layer {
    pub(crate) fn new(id:LayerId,name:String,kind:LayerKind)->Self { Self {id,name,kind,parent_layer:None,ordered_child_layers:vec![],ordered_root_entities:vec![],visible:true,locked:false,solo:false} }
}
#[cfg_attr(feature="snapshot-json",derive(serde::Serialize,serde::Deserialize))]
#[derive(Debug,Clone,Copy,PartialEq,Eq)]
pub enum EntityKind { Object, Group }
#[cfg_attr(feature="snapshot-json",derive(serde::Serialize,serde::Deserialize))]
#[derive(Debug,Clone,Copy,PartialEq)]
pub struct Appearance { pub fill:Paint,pub stroke:StrokeSpec,pub opacity:f64,pub blend_mode:BlendMode,pub visible:bool }
impl Default for Appearance { fn default()->Self { Self {fill:Paint::None,stroke:StrokeSpec {paint:Paint::None,width:0.0,cap:LineCap::Butt,join:LineJoin::Miter},opacity:1.0,blend_mode:BlendMode::Normal,visible:true} } }
impl Appearance { pub fn valid(self)->bool { self.fill.is_valid() && self.stroke.is_valid() && (0.0..=1.0).contains(&self.opacity) } }
#[cfg_attr(feature="snapshot-json",derive(serde::Serialize,serde::Deserialize))]
#[derive(Debug,Clone,PartialEq,Eq)]
pub struct ExtensionData { pub version:u32, pub bytes:Vec<u8> }
#[cfg_attr(feature="snapshot-json",derive(serde::Serialize,serde::Deserialize))]
#[derive(Debug,Clone,PartialEq,Default)]
pub struct ComponentMap {
    pub transform:Transform,
    pub appearance:Option<Appearance>,
    #[cfg_attr(feature="snapshot-json",serde(default))]
    pub rectangle:Option<flush_geometry::Rectangle>,
    #[cfg_attr(feature="snapshot-json",serde(default))]
    pub vector_path:Option<flush_geometry::VectorPath>,
    #[cfg_attr(feature="snapshot-json",serde(default))]
    pub primitive:Option<flush_geometry::ParametricShape>,
    #[cfg_attr(feature="snapshot-json",serde(default))]
    pub width_profile:Vec<flush_geometry::WidthSample>,
    pub asset_refs:Vec<AssetId>,
    /// Opaque extension data; never executed or interpreted by document.
    pub extensions:BTreeMap<ComponentTypeId,ExtensionData>,
}
impl ComponentMap {
    pub fn validate(&self)->Result<(),DocumentError> {
        self.transform.matrix().map_err(|_|DocumentError::InvalidProperty)?;
        if self.vector_path.as_ref().is_some_and(|v|v.validate().is_err()) || (self.vector_path.is_some() && self.rectangle.is_some()) {return Err(DocumentError::InvalidComponent);}
        if self.primitive.is_some_and(|s|!self.vector_path.as_ref().is_some_and(|p|s.matches_path(p))||(!s.closed()&&self.appearance.is_some_and(|a|a.fill!=Paint::None))) {return Err(DocumentError::InvalidComponent);}
        if !self.width_profile.is_empty() && (self.primitive.is_some() || !self.vector_path.as_ref().is_some_and(|p|p.width_outline(&self.width_profile).is_ok()) || !self.appearance.is_some_and(|a|a.fill==Paint::None && matches!(a.stroke.paint,Paint::Solid(_)) && a.stroke.width>0. && a.stroke.cap==LineCap::Butt)) {return Err(DocumentError::InvalidComponent);}
        if self.rectangle.is_some_and(|r|!r.valid()) {return Err(DocumentError::InvalidComponent);}
        if self.appearance.is_some_and(|a|matches!(a.fill,Paint::Gradient(_))) && self.rectangle.is_none() && !self.vector_path.as_ref().is_some_and(|p|p.contours().iter().all(|c|c.closed) && p.bounds().is_ok_and(|b|b.max.x>b.min.x && b.max.y>b.min.y)) {return Err(DocumentError::InvalidComponent);}
        if self.appearance.is_some_and(|a|!a.valid()) {return Err(DocumentError::InvalidProperty);}
        if self.asset_refs.len()>4096 || self.asset_refs.iter().collect::<BTreeSet<_>>().len()!=self.asset_refs.len() {return Err(DocumentError::InvalidComponent);}
        if self.extensions.len()>64 {return Err(DocumentError::BudgetExceeded);}
        let mut total=0usize;
        for (id,v) in &self.extensions {
            let n=id.as_str();
            if !n.contains('.') || n.starts_with("flush.") || n.starts_with("transform.") || n.starts_with("appearance.") || n.starts_with("vector.") || v.version==0 {return Err(DocumentError::InvalidComponent);}
            total=total.checked_add(v.bytes.len()).ok_or(DocumentError::BudgetExceeded)?;
        }
        if total>1024*1024 {return Err(DocumentError::BudgetExceeded);}
        Ok(())
    }
    /// Only authored V01 native properties. Geometry and derived sources are deferred.
    pub(crate) fn set_property(&mut self,id:&str,value:PropertyValue)->Result<(),DocumentError> {
        let spec=v01_properties().into_iter().find(|p|p.id==id).ok_or(DocumentError::Unsupported)?;
        spec.validate_edit(&value).map_err(|_|DocumentError::InvalidProperty)?;
        use PropertyValue as V;
        let mut next=self.clone();
        match (id,value) {
            ("transform.position",V::Vec2(v))=>next.transform.position=v,
            ("transform.depth",V::Scalar(v))=>next.transform.depth=v,
            ("transform.pivot",V::Vec2(v))=>next.transform.pivot=v,
            ("transform.rotation",V::Angle(v))=>next.transform.rotation=v,
            ("transform.scale",V::Vec2(v))=>next.transform.scale=v,
            ("transform.skew",V::Vec2(v))=>next.transform.skew=v,
            ("vector.rectangle.width",V::Scalar(v))=>next.rectangle.as_mut().ok_or(DocumentError::InvalidComponent)?.width=v,
            ("vector.rectangle.height",V::Scalar(v))=>next.rectangle.as_mut().ok_or(DocumentError::InvalidComponent)?.height=v,
            ("vector.rectangle.radii",V::Vec4(v))=>next.rectangle.as_mut().ok_or(DocumentError::InvalidComponent)?.radii=v,
            ("appearance.fill",V::Paint(v))=>next.appearance.as_mut().ok_or(DocumentError::InvalidComponent)?.fill=v,
            ("appearance.stroke",V::Stroke(v))=>next.appearance.as_mut().ok_or(DocumentError::InvalidComponent)?.stroke=v,
            ("appearance.opacity",V::Scalar(v))=>next.appearance.as_mut().ok_or(DocumentError::InvalidComponent)?.opacity=v,
            ("appearance.blendMode",V::BlendMode(v))=>next.appearance.as_mut().ok_or(DocumentError::InvalidComponent)?.blend_mode=v,
            ("appearance.visible",V::Boolean(v))=>next.appearance.as_mut().ok_or(DocumentError::InvalidComponent)?.visible=v,
            _=>return Err(DocumentError::Unsupported),
        }
        next.validate()?;*self=next;Ok(())
    }
}
#[cfg_attr(feature="snapshot-json",derive(serde::Serialize,serde::Deserialize))]
#[derive(Debug,Clone,PartialEq)]
pub struct Entity {
    pub id:EntityId,pub name:String,pub kind:EntityKind,pub layer_id:LayerId,pub parent_id:Option<EntityId>,pub ordered_children:Vec<EntityId>,pub locked:bool,pub components:ComponentMap,
}
