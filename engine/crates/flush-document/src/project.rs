use std::collections::{BTreeMap,BTreeSet};
use flush_assets::{Asset,AssetError,AssetKind,AssetOrigin,AssetRegistry};
use flush_types::{AssetId,CompositionId,EntityId,LayerId,ProjectId,PropertyValue};
use crate::{ComponentMap,Entity,EntityKind,Layer,LayerKind};

pub const SNAPSHOT_VERSION:u32=6;
pub const MAX_COMPOSITIONS:usize=1024;
pub const MAX_LAYERS:usize=16384;
pub const MAX_ENTITIES:usize=100_000;
pub const MAX_ASSETS:usize=100_000;
#[derive(Debug,Clone,PartialEq,Eq)]
pub enum DocumentError { InvalidName, InvalidSettings, InvalidProperty, InvalidComponent, MissingComposition, MissingLayer, MissingEntity, InvalidHierarchy, DuplicateIdentity, InvalidAllocator, Locked, BudgetExceeded, Unsupported, InvalidSnapshot, Asset(AssetError) }
impl From<AssetError> for DocumentError { fn from(e:AssetError)->Self { Self::Asset(e) } }
impl std::fmt::Display for DocumentError { fn fmt(&self,f:&mut std::fmt::Formatter<'_>)->std::fmt::Result {write!(f,"document error: {self:?}")} }
impl std::error::Error for DocumentError {}
fn name_valid(s:&str)->bool { !s.trim().is_empty() && s.len()<=1024 && !s.contains('\0') }
fn check_name(s:&str)->Result<(),DocumentError> { if name_valid(s) {Ok(())} else {Err(DocumentError::InvalidName)} }

// Only positive rationals needed for composition settings. Signed time/subframes
// and remapping are the responsibility of flush-animation in V03.
#[cfg_attr(feature="snapshot-json",derive(serde::Serialize,serde::Deserialize))]
#[derive(Debug,Clone,Copy,PartialEq,Eq)]
pub struct PositiveRational {
    #[cfg_attr(feature="snapshot-json",serde(with="decimal_u64"))]
    numerator:u64,
    #[cfg_attr(feature="snapshot-json",serde(with="decimal_u64"))]
    denominator:u64,
}
fn gcd(mut a:u64,mut b:u64)->u64 {while b!=0 {let r=a%b;a=b;b=r;}a}
impl PositiveRational {
    pub fn new(n:u64,d:u64)->Result<Self,DocumentError> {if n==0||d==0{return Err(DocumentError::InvalidSettings);}let g=gcd(n,d);Ok(Self {numerator:n/g,denominator:d/g})}
    pub fn numerator(self)->u64 {self.numerator}
    pub fn denominator(self)->u64 {self.denominator}
    fn valid(self)->bool {self.numerator>0 && self.denominator>0 && gcd(self.numerator,self.denominator)==1}
}
#[cfg_attr(feature="snapshot-json",derive(serde::Serialize,serde::Deserialize))]
#[derive(Debug,Clone,Copy,PartialEq,Eq)]
pub struct SceneSettings {pub width:u32,pub height:u32,pub fps:PositiveRational,pub duration:PositiveRational}
impl SceneSettings {
    pub fn from_frames(width:u32,height:u32,fps:PositiveRational,frames:u64)->Result<Self,DocumentError> {
        if !fps.valid()||frames==0{return Err(DocumentError::InvalidSettings);}
        let g=gcd(frames,fps.numerator());
        let n=(frames/g).checked_mul(fps.denominator()).ok_or(DocumentError::InvalidSettings)?;
        let result=Self {width,height,fps,duration:PositiveRational::new(n,fps.numerator()/g)?};result.validate()?;Ok(result)
    }
    pub fn validate(self)->Result<(),DocumentError> {
        if self.width==0||self.height==0||self.width>32768||self.height>32768||!self.fps.valid()||!self.duration.valid() {return Err(DocumentError::InvalidSettings);}Ok(())
    }
}
#[cfg_attr(feature="snapshot-json",derive(serde::Serialize,serde::Deserialize))]
#[derive(Debug,Clone,Copy,PartialEq,Eq)]
pub enum CompositionKind { Scene, SymbolDefinition }
#[cfg_attr(feature="snapshot-json",derive(serde::Serialize,serde::Deserialize))]
#[derive(Debug,Clone,PartialEq)]
pub struct Composition {
    #[cfg_attr(feature="snapshot-json",serde(default))]
    pub tracks:BTreeMap<flush_types::TrackId,flush_animation::Track>,
    pub id:CompositionId,pub name:String,pub kind:CompositionKind,pub settings:SceneSettings,
    pub layer_order:Vec<LayerId>,pub layers:BTreeMap<LayerId,Layer>,pub entities:BTreeMap<EntityId,Entity>,
}
#[cfg_attr(feature="snapshot-json",derive(serde::Serialize,serde::Deserialize))]
#[derive(Debug,Clone,PartialEq)]
pub struct ProjectSnapshot {
    pub id:ProjectId,pub schema_version:u32,pub name:String,
    /// High-water mark; never restore this counter from an undo patch.
    #[cfg_attr(feature="snapshot-json",serde(with="decimal_u128"))]
    pub next_id:u128,
    pub scene_order:Vec<CompositionId>,pub compositions:BTreeMap<CompositionId,Composition>,pub assets:AssetRegistry,
}
/// The only mutable owner of authored content; callers get read-only views or
/// detached snapshots. Revision and transaction ownership arrive in v0.0.15.
#[derive(Debug,Clone,PartialEq)]
pub struct Project {data:ProjectSnapshot}
impl Project {
    pub fn new(id:ProjectId,name:String,settings:SceneSettings)->Result<Self,DocumentError> {
        check_name(&name)?;settings.validate()?;
        let mut p=Self {data:ProjectSnapshot {id,schema_version:SNAPSHOT_VERSION,name,next_id:1,scene_order:vec![],compositions:BTreeMap::new(),assets:AssetRegistry::default()}};
        p.create_scene("Scene 01".into(),settings)?;Ok(p)
    }
    pub fn id(&self)->ProjectId {self.data.id}
    pub fn name(&self)->&str {&self.data.name}
    pub fn scene_order(&self)->&[CompositionId] {&self.data.scene_order}
    pub fn composition(&self,id:CompositionId)->Result<&Composition,DocumentError> {self.data.compositions.get(&id).ok_or(DocumentError::MissingComposition)}
    pub fn entity(&self,composition:CompositionId,id:EntityId)->Result<&Entity,DocumentError> {self.composition(composition)?.entities.get(&id).ok_or(DocumentError::MissingEntity)}
    pub fn assets(&self)->&AssetRegistry {&self.data.assets}
    pub fn snapshot(&self)->ProjectSnapshot {self.data.clone()}
    pub fn from_snapshot(data:ProjectSnapshot)->Result<Self,DocumentError> {validate_snapshot(&data)?;Ok(Self {data})}
    pub fn validate(&self)->Result<(),DocumentError> {validate_snapshot(&self.data)}
    pub fn reserve_geometry_ids(&mut self,count:u128)->Result<u128,DocumentError>{if count==0||count>2049{return Err(DocumentError::BudgetExceeded)}self.reserve(count)}
    pub fn reserve_animation_id(&mut self)->Result<u128,DocumentError>{self.reserve(1)}
    fn reserve(&mut self,count:u128)->Result<u128,DocumentError> {
        let first=self.data.next_id;self.data.next_id=first.checked_add(count).ok_or(DocumentError::InvalidAllocator)?;Ok(first)
    }
    pub fn create_scene(&mut self,name:String,settings:SceneSettings)->Result<CompositionId,DocumentError> {
        check_name(&name)?;settings.validate()?;if self.data.compositions.len()>=MAX_COMPOSITIONS{return Err(DocumentError::BudgetExceeded);}
        let n=self.reserve(2)?;let id=CompositionId::from_u128(n).map_err(|_|DocumentError::InvalidAllocator)?;let layer=LayerId::from_u128(n+1).map_err(|_|DocumentError::InvalidAllocator)?;
        let c=Composition {id,name,kind:CompositionKind::Scene,settings,layer_order:vec![layer],layers:BTreeMap::from([(layer,Layer::new(layer,"Layer 01".into(),LayerKind::Drawing))]),entities:BTreeMap::new(),tracks:BTreeMap::new()};
        self.data.compositions.insert(id,c);self.data.scene_order.push(id);Ok(id)
    }
    /// Validate before modifying authored composition settings.
    pub fn configure_scene(&mut self,id:CompositionId,settings:SceneSettings)->Result<(),DocumentError> {
        settings.validate()?;
        if self.composition(id)?.tracks.values().flat_map(|t|&t.keys).any(|k|!k.time.before_duration(settings.duration.numerator(),settings.duration.denominator())){return Err(DocumentError::InvalidProperty)}
        self.data.compositions.get_mut(&id).ok_or(DocumentError::MissingComposition)?.settings=settings;
        Ok(())
    }
    pub fn create_layer(&mut self,composition:CompositionId,name:String,kind:LayerKind)->Result<LayerId,DocumentError> {
        check_name(&name)?;if self.composition(composition)?.layers.len()>=MAX_LAYERS{return Err(DocumentError::BudgetExceeded);}
        if !matches!(kind,LayerKind::Group|LayerKind::Drawing){return Err(DocumentError::Unsupported);}
        let id=LayerId::from_u128(self.reserve(1)?).map_err(|_|DocumentError::InvalidAllocator)?;
        let c=self.data.compositions.get_mut(&composition).expect("validated composition");c.layers.insert(id,Layer::new(id,name,kind));c.layer_order.push(id);Ok(id)
    }
    pub fn create_entity(&mut self,composition:CompositionId,layer:LayerId,name:String,kind:EntityKind,components:ComponentMap)->Result<EntityId,DocumentError> {
        check_name(&name)?;components.validate()?;if kind!=EntityKind::Object&&(components.rectangle.is_some()||components.vector_path.is_some()){return Err(DocumentError::InvalidComponent);}for id in &components.asset_refs {self.data.assets.resolve(*id)?;}
        let c=self.composition(composition)?;if c.entities.len()>=MAX_ENTITIES{return Err(DocumentError::BudgetExceeded);}
        let l=c.layers.get(&layer).ok_or(DocumentError::MissingLayer)?;if l.kind!=LayerKind::Drawing{return Err(DocumentError::InvalidHierarchy);}if layer_locked(c,layer)?{return Err(DocumentError::Locked);}
        let id=EntityId::from_u128(self.reserve(1)?).map_err(|_|DocumentError::InvalidAllocator)?;
        let c=self.data.compositions.get_mut(&composition).expect("validated composition");c.entities.insert(id,Entity {id,name,kind,layer_id:layer,parent_id:None,ordered_children:vec![],locked:false,components});c.layers.get_mut(&layer).expect("validated layer").ordered_root_entities.push(id);Ok(id)
    }
    /// Undo of a root leaf insertion. Reject mismatched identity, order or data.
    pub fn remove_inserted_root(&mut self,composition:CompositionId,entity:&Entity,index:usize)->Result<(),DocumentError>{
        let c=self.composition(composition)?;let l=c.layers.get(&entity.layer_id).ok_or(DocumentError::MissingLayer)?;
        if c.tracks.values().any(|t|t.entity==entity.id)||entity.parent_id.is_some()||!entity.ordered_children.is_empty()||c.entities.get(&entity.id)!=Some(entity)||l.ordered_root_entities.get(index)!=Some(&entity.id){return Err(DocumentError::InvalidHierarchy);}
        let c=self.data.compositions.get_mut(&composition).unwrap();c.layers.get_mut(&entity.layer_id).unwrap().ordered_root_entities.remove(index);c.entities.remove(&entity.id);Ok(())
    }
    /// Replay reserved identity, preserving the high-water mark. Validate before publication.
    pub fn restore_inserted_root(&mut self,composition:CompositionId,entity:&Entity,index:usize)->Result<(),DocumentError>{
        let mut next=self.clone();let c=next.data.compositions.get_mut(&composition).ok_or(DocumentError::MissingComposition)?;
        if entity.parent_id.is_some()||!entity.ordered_children.is_empty()||c.entities.contains_key(&entity.id){return Err(DocumentError::InvalidHierarchy);}
        let l=c.layers.get_mut(&entity.layer_id).ok_or(DocumentError::MissingLayer)?;
        if index>l.ordered_root_entities.len(){return Err(DocumentError::InvalidHierarchy);}l.ordered_root_entities.insert(index,entity.id);c.entities.insert(entity.id,entity.clone());next.validate()?;*self=next;Ok(())
    }
    /// Atomically replace the authored transform; never expose a partially changed pivot or skew.
    pub fn set_transform(&mut self,composition:CompositionId,id:EntityId,transform:flush_math::Transform)->Result<(),DocumentError>{
        let c=self.composition(composition)?;crate::hierarchy::editable(c,id)?;
        let mut next=self.entity(composition,id)?.components.clone();next.transform=transform;next.validate()?;
        self.data.compositions.get_mut(&composition).unwrap().entities.get_mut(&id).unwrap().components=next;Ok(())
    }
    pub fn set_property(&mut self,composition:CompositionId,id:EntityId,property:&str,value:PropertyValue)->Result<(),DocumentError> {
        let c=self.composition(composition)?;let e=c.entities.get(&id).ok_or(DocumentError::MissingEntity)?;
        if layer_locked(c,e.layer_id)?||entity_locked(c,id)?{return Err(DocumentError::Locked);}
        self.data.compositions.get_mut(&composition).expect("validated composition").entities.get_mut(&id).expect("validated entity").components.set_property(property,value)
    }
    pub fn register_asset(&mut self,name:String,kind:AssetKind,sha256:String,origin:AssetOrigin,metadata:BTreeMap<String,String>)->Result<AssetId,DocumentError> {
        if self.data.assets.entries().len()>=MAX_ASSETS{return Err(DocumentError::BudgetExceeded);}
        let id=AssetId::from_u128(self.data.next_id).map_err(|_|DocumentError::InvalidAllocator)?;
        let a=Asset {id,name,kind,sha256,origin,metadata};a.validate()?;self.reserve(1)?;self.data.assets.insert(a)?;Ok(id)
    }
    /// Development-only logical snapshot. Not the .flush container or a migration API.
    #[cfg(feature="snapshot-json")]
    pub fn to_snapshot_json(&self)->Result<Vec<u8>,DocumentError> {
        self.validate()?;let bytes=serde_json::to_vec(&self.data).map_err(|_|DocumentError::InvalidSnapshot)?;if bytes.len()>MAX_SNAPSHOT_BYTES{return Err(DocumentError::BudgetExceeded);}Ok(bytes)
    }
    #[cfg(feature="snapshot-json")]
    pub fn from_snapshot_json(bytes:&[u8])->Result<Self,DocumentError> {
        if bytes.len()>MAX_SNAPSHOT_BYTES{return Err(DocumentError::BudgetExceeded);}
        let mut data:ProjectSnapshot=serde_json::from_slice(bytes).map_err(|_|DocumentError::InvalidSnapshot)?;
        if matches!(data.schema_version,1|2|3|4|5) {if data.compositions.values().any(|c|(data.schema_version==1&&!c.tracks.is_empty())||c.entities.values().any(|e|(data.schema_version<5&&!e.components.width_profile.is_empty())||e.components.appearance.is_some_and(|a|matches!(a.fill,flush_types::Paint::Gradient(_))||matches!(a.stroke.paint,flush_types::Paint::Gradient(_)))||(data.schema_version<4&&e.components.primitive.is_some())||(data.schema_version<3&&e.components.vector_path.is_some()))){return Err(DocumentError::InvalidSnapshot)}data.schema_version=SNAPSHOT_VERSION;}
        Self::from_snapshot(data)
    }
}
#[cfg(feature="snapshot-json")]
pub const MAX_SNAPSHOT_BYTES:usize=64*1024*1024;
fn layer_locked(c:&Composition,mut id:LayerId)->Result<bool,DocumentError> {loop {let l=c.layers.get(&id).ok_or(DocumentError::MissingLayer)?;if l.locked{return Ok(true);}match l.parent_layer{Some(p)=>id=p,None=>return Ok(false)}}}
fn entity_locked(c:&Composition,mut id:EntityId)->Result<bool,DocumentError> {loop {let e=c.entities.get(&id).ok_or(DocumentError::MissingEntity)?;if e.locked{return Ok(true);}match e.parent_id{Some(p)=>id=p,None=>return Ok(false)}}}
fn record_id(seen:&mut BTreeSet<u128>,id:u128,next:u128)->Result<(),DocumentError> {if id>=next{return Err(DocumentError::InvalidAllocator);}if !seen.insert(id){return Err(DocumentError::DuplicateIdentity);}Ok(())}
fn validate_snapshot(p:&ProjectSnapshot)->Result<(),DocumentError> {
    if p.schema_version!=SNAPSHOT_VERSION{return Err(DocumentError::Unsupported);}check_name(&p.name)?;
    if p.next_id==0{return Err(DocumentError::InvalidAllocator);}
    if p.compositions.is_empty()||p.scene_order.len()!=p.compositions.len(){return Err(DocumentError::InvalidHierarchy);}
    if p.compositions.len()>MAX_COMPOSITIONS||p.assets.entries().len()>MAX_ASSETS{return Err(DocumentError::BudgetExceeded);}
    p.assets.validate()?;let mut ids=BTreeSet::new();for id in p.assets.entries().keys(){record_id(&mut ids,id.as_u128(),p.next_id)?;}
    let mut scenes=BTreeSet::new();for id in &p.scene_order {if !scenes.insert(*id)||!p.compositions.contains_key(id){return Err(DocumentError::InvalidHierarchy);}}
    for (id,c) in &p.compositions {
        if *id!=c.id{return Err(DocumentError::InvalidHierarchy);}record_id(&mut ids,id.as_u128(),p.next_id)?;check_name(&c.name)?;c.settings.validate()?;
        if c.kind!=CompositionKind::Scene{return Err(DocumentError::Unsupported);}
        if c.layers.is_empty(){return Err(DocumentError::InvalidHierarchy);}if c.layers.len()>MAX_LAYERS||c.entities.len()>MAX_ENTITIES{return Err(DocumentError::BudgetExceeded);}
        for (lid,l) in &c.layers {if *lid!=l.id{return Err(DocumentError::InvalidHierarchy);}record_id(&mut ids,lid.as_u128(),p.next_id)?;check_name(&l.name)?;if l.kind!=LayerKind::Group&&!l.ordered_child_layers.is_empty(){return Err(DocumentError::InvalidHierarchy);}if l.kind!=LayerKind::Drawing&&!l.ordered_root_entities.is_empty(){return Err(DocumentError::InvalidHierarchy);}}
        for (eid,e) in &c.entities {if *eid!=e.id{return Err(DocumentError::InvalidHierarchy);}record_id(&mut ids,eid.as_u128(),p.next_id)?;check_name(&e.name)?;e.components.validate()?;if e.kind!=EntityKind::Object&&(e.components.rectangle.is_some()||e.components.vector_path.is_some()){return Err(DocumentError::InvalidComponent);}if e.kind!=EntityKind::Group&&!e.ordered_children.is_empty(){return Err(DocumentError::InvalidHierarchy);}if let Some(path)=&e.components.vector_path{record_id(&mut ids,path.id().as_u128(),p.next_id)?;for contour in path.contours(){for v in &contour.vertices{record_id(&mut ids,v.id.as_u128(),p.next_id)?;}for s in &contour.segments{record_id(&mut ids,s.id.as_u128(),p.next_id)?;}}}for a in &e.components.asset_refs{p.assets.resolve(*a)?;}}
        if c.tracks.len()>flush_animation::MAX_TRACKS_PER_SCENE{return Err(DocumentError::BudgetExceeded)}
        let mut channels=BTreeSet::new();let mut total=0usize;
        for (tid,t) in &c.tracks {
            if *tid!=t.id||!channels.insert((t.entity,t.channel)){return Err(DocumentError::InvalidProperty)}
            record_id(&mut ids,tid.as_u128(),p.next_id)?;
            let entity=c.entities.get(&t.entity).ok_or(DocumentError::MissingEntity)?;
            if t.channel==flush_animation::Channel::Opacity&&(entity.components.appearance.is_none()||entity.components.rectangle.is_none()){return Err(DocumentError::InvalidComponent)}
            t.validate().map_err(|_|DocumentError::InvalidProperty)?;
            total+=t.keys.len();if total>flush_animation::MAX_KEYS_PER_SCENE{return Err(DocumentError::BudgetExceeded)}
            for k in &t.keys {record_id(&mut ids,k.id.as_u128(),p.next_id)?;if !k.time.before_duration(c.settings.duration.numerator(),c.settings.duration.denominator()){return Err(DocumentError::InvalidProperty)}}
        }
        // Iterative walks enforce unique reachability, reciprocal ownership and
        // reject disconnected cycles without recursion or unbounded stack depth.
        let mut layers=BTreeSet::new();let mut entities=BTreeSet::new();
        let mut ls:Vec<_>=c.layer_order.iter().map(|id|(*id,None)).collect();
        while let Some((lid,parent))=ls.pop(){let l=c.layers.get(&lid).ok_or(DocumentError::MissingLayer)?;if l.parent_layer!=parent||!layers.insert(lid){return Err(DocumentError::InvalidHierarchy);}ls.extend(l.ordered_child_layers.iter().map(|id|(*id,Some(lid))));
            let mut es:Vec<_>=l.ordered_root_entities.iter().map(|id|(*id,None)).collect();while let Some((eid,ep))=es.pop(){let e=c.entities.get(&eid).ok_or(DocumentError::MissingEntity)?;if e.parent_id!=ep||e.layer_id!=lid||!entities.insert(eid){return Err(DocumentError::InvalidHierarchy);}es.extend(e.ordered_children.iter().map(|id|(*id,Some(eid))));}
        }
        if layers.len()!=c.layers.len()||entities.len()!=c.entities.len(){return Err(DocumentError::InvalidHierarchy);}
    }Ok(())
}
#[cfg(feature="snapshot-json")]
macro_rules! decimal_serde {($module:ident,$ty:ty)=>{mod $module {pub fn serialize<S:serde::Serializer>(v:&$ty,s:S)->Result<S::Ok,S::Error>{s.serialize_str(&v.to_string())}pub fn deserialize<'de,D:serde::Deserializer<'de>>(d:D)->Result<$ty,D::Error>{let s=<String as serde::Deserialize>::deserialize(d)?;s.parse().map_err(serde::de::Error::custom)}}};}
#[cfg(feature="snapshot-json")]
decimal_serde!(decimal_u64,u64);
#[cfg(feature="snapshot-json")]
decimal_serde!(decimal_u128,u128);

#[cfg(test)]
mod tests {
    use super::*;use crate::{Appearance,ExtensionData};use flush_types::{ComponentTypeId,Vec2};
    fn sample()->(Project,CompositionId,LayerId,EntityId){let mut p=Project::new(ProjectId::from_u128(99).unwrap(),"Flush test".into(),SceneSettings::from_frames(1920,1080,PositiveRational::new(24,1).unwrap(),120).unwrap()).unwrap();let c=p.scene_order()[0];let l=p.composition(c).unwrap().layer_order[0];let e=p.create_entity(c,l,"Object".into(),EntityKind::Object,ComponentMap{appearance:Some(Appearance::default()),..Default::default()}).unwrap();(p,c,l,e)}
    #[test] fn new_project_and_order(){let (mut p,c,l,e)=sample();let next=p.create_entity(c,l,"Second".into(),EntityKind::Group,ComponentMap::default()).unwrap();assert_eq!(p.composition(c).unwrap().layers[&l].ordered_root_entities,vec![e,next]);assert!(next.as_u128()>e.as_u128());p.validate().unwrap();}
    #[test] fn independent_scenes(){let (mut p,c,l,_)=sample();let other=p.create_scene("Second".into(),p.composition(c).unwrap().settings).unwrap();assert_eq!(p.create_entity(other,l,"No".into(),EntityKind::Object,ComponentMap::default()),Err(DocumentError::MissingLayer));assert_eq!(p.scene_order(),&[c,other]);p.validate().unwrap();}
    #[test] fn exact_duration(){let s=SceneSettings::from_frames(1920,1080,PositiveRational::new(30000,1001).unwrap(),30).unwrap();assert_eq!(s.duration,PositiveRational::new(1001,1000).unwrap());assert!(PositiveRational::new(1,0).is_err());assert!(SceneSettings::from_frames(0,1080,s.fps,30).is_err());assert!(SceneSettings::from_frames(10,10,PositiveRational::new(1,u64::MAX).unwrap(),2).is_err());}
    #[test] fn edit_and_reject_without_mutating(){let (mut p,c,_,e)=sample();p.set_property(c,e,"transform.position",PropertyValue::Vec2(Vec2::new(20.0,3.0))).unwrap();assert_eq!(p.entity(c,e).unwrap().components.transform.position.x,20.0);let before=p.snapshot();assert_eq!(p.set_property(c,e,"appearance.opacity",PropertyValue::Scalar(2.0)),Err(DocumentError::InvalidProperty));assert_eq!(p.snapshot(),before);assert_eq!(p.set_property(c,e,"vector.rectangle.width",PropertyValue::Scalar(20.0)),Err(DocumentError::Unsupported));}
    #[test] fn layer_lock(){let (p,c,l,e)=sample();let mut s=p.snapshot();s.compositions.get_mut(&c).unwrap().layers.get_mut(&l).unwrap().locked=true;let mut p=Project::from_snapshot(s).unwrap();let before=p.snapshot();assert_eq!(p.set_property(c,e,"transform.position",PropertyValue::Vec2(Vec2::ONE)),Err(DocumentError::Locked));assert_eq!(p.create_entity(c,l,"No".into(),EntityKind::Object,ComponentMap::default()),Err(DocumentError::Locked));assert_eq!(p.snapshot(),before);}
    #[test] fn dangling_and_duplicate(){let (p,c,l,e)=sample();let mut s=p.snapshot();s.compositions.get_mut(&c).unwrap().layers.get_mut(&l).unwrap().ordered_root_entities.push(e);assert_eq!(Project::from_snapshot(s),Err(DocumentError::InvalidHierarchy));let mut s=p.snapshot();s.compositions.get_mut(&c).unwrap().entities.get_mut(&e).unwrap().components.asset_refs.push(AssetId::from_u128(999).unwrap());assert!(matches!(Project::from_snapshot(s),Err(DocumentError::Asset(AssetError::Missing(_)))));}
    #[test] fn disconnected_cycle(){let (p,c,l,e)=sample();let mut s=p.snapshot();let comp=s.compositions.get_mut(&c).unwrap();comp.layers.get_mut(&l).unwrap().ordered_root_entities.clear();let node=comp.entities.get_mut(&e).unwrap();node.kind=EntityKind::Group;node.parent_id=Some(e);node.ordered_children.push(e);assert_eq!(Project::from_snapshot(s),Err(DocumentError::InvalidHierarchy));}
    #[test] fn valid_nested_snapshot_and_inherited_lock(){let (mut p,c,l,e)=sample();let g=p.create_entity(c,l,"Group".into(),EntityKind::Group,ComponentMap::default()).unwrap();let mut s=p.snapshot();let comp=s.compositions.get_mut(&c).unwrap();comp.layers.get_mut(&l).unwrap().ordered_root_entities.retain(|id|*id!=e);comp.entities.get_mut(&e).unwrap().parent_id=Some(g);let group=comp.entities.get_mut(&g).unwrap();group.ordered_children.push(e);group.locked=true;let mut p=Project::from_snapshot(s).unwrap();assert_eq!(p.set_property(c,e,"transform.position",PropertyValue::Vec2(Vec2::ONE)),Err(DocumentError::Locked));}
    #[test] fn snapshot_roundtrip_and_allocator(){let (mut p,c,l,_)=sample();let a=p.register_asset("Picture".into(),AssetKind::Image,"a".repeat(64),AssetOrigin::Embedded,BTreeMap::new()).unwrap();let mut components=ComponentMap{asset_refs:vec![a],..Default::default()};components.extensions.insert(ComponentTypeId::new("community.sample").unwrap(),ExtensionData{version:1,bytes:vec![0,7,255]});let e=p.create_entity(c,l,"Ext".into(),EntityKind::Object,components).unwrap();let mut q=Project::from_snapshot(p.snapshot()).unwrap();assert_eq!(q,p);assert!(q.create_entity(c,l,"Next".into(),EntityKind::Object,ComponentMap::default()).unwrap().as_u128()>e.as_u128());}
    #[test] fn invalid_allocator(){let (p,_,_,e)=sample();let mut s=p.snapshot();s.next_id=e.as_u128();assert_eq!(Project::from_snapshot(s),Err(DocumentError::InvalidAllocator));}
    #[test] fn reserved_extension_rejected(){let mut x=ComponentMap::default();x.extensions.insert(ComponentTypeId::new("flush.transform").unwrap(),ExtensionData{version:1,bytes:vec![]});assert_eq!(x.validate(),Err(DocumentError::InvalidComponent));}
    #[cfg(feature="snapshot-json")]
    #[test] fn json_byte_roundtrip(){let (mut p,c,l,_)=sample();let a=p.register_asset("Asset".into(),AssetKind::Image,"f".repeat(64),AssetOrigin::External{locator:"local.png".into()},BTreeMap::new()).unwrap();let mut components=ComponentMap{asset_refs:vec![a],appearance:Some(Appearance::default()),..Default::default()};components.extensions.insert(ComponentTypeId::new("community.unknown").unwrap(),ExtensionData{version:3,bytes:vec![0,255,17]});let e=p.create_entity(c,l,"Unknown".into(),EntityKind::Object,components).unwrap();p.set_property(c,e,"transform.position",PropertyValue::Vec2(Vec2::new(0.12345678901234567,-5.25))).unwrap();let bytes=p.to_snapshot_json().unwrap();let q=Project::from_snapshot_json(&bytes).unwrap();assert_eq!(p,q);assert_eq!(q.to_snapshot_json().unwrap(),bytes);assert!(Project::from_snapshot_json(b"{}").is_err());let mut bad=p.snapshot();bad.schema_version=99;assert_eq!(Project::from_snapshot_json(&serde_json::to_vec(&bad).unwrap()),Err(DocumentError::Unsupported));}
}

#[cfg(all(test,feature="snapshot-json"))]
mod animation_migration_tests{use super::*;
 #[test]fn legacy_snapshot_migrates_empty_tracks(){let p=Project::new(ProjectId::from_u128(99).unwrap(),"Legacy".into(),SceneSettings::from_frames(640,480,PositiveRational::new(24,1).unwrap(),48).unwrap()).unwrap();let mut data:serde_json::Value=serde_json::from_slice(&p.to_snapshot_json().unwrap()).unwrap();data["schema_version"]=serde_json::json!(1);for c in data["compositions"].as_object_mut().unwrap().values_mut(){c.as_object_mut().unwrap().remove("tracks");}assert_eq!(Project::from_snapshot_json(&serde_json::to_vec(&data).unwrap()).unwrap(),p);}
}

#[cfg(all(test,feature="snapshot-json"))]
mod gradient_migration_tests {use super::*;use flush_types::*;
 #[test]fn gradient_snapshot_roundtrip_and_legacy_guard(){let mut p=Project::new(ProjectId::from_u128(99).unwrap(),"Gradient".into(),SceneSettings::from_frames(640,480,PositiveRational::new(24,1).unwrap(),48).unwrap()).unwrap();let c=p.scene_order()[0];let l=p.composition(c).unwrap().layer_order[0];let g=GradientSpec{kind:GradientKind::Radial,start:Vec2::new(0.5,0.5),end:Vec2::ONE,colors:[Color::BLACK,Color{r:1.,g:1.,b:1.,a:0.}],spread:GradientSpread::Pad};p.create_entity(c,l,"Gradient".into(),EntityKind::Object,ComponentMap{rectangle:Some(flush_geometry::Rectangle{width:40.,height:30.,radii:[0.;4]}),appearance:Some(crate::Appearance{fill:Paint::Gradient(g),..Default::default()}),..Default::default()}).unwrap();let bytes=p.to_snapshot_json().unwrap();assert_eq!(Project::from_snapshot_json(&bytes).unwrap(),p);let mut s=p.snapshot();s.schema_version=5;assert_eq!(Project::from_snapshot_json(&serde_json::to_vec(&s).unwrap()),Err(DocumentError::InvalidSnapshot));}
}
