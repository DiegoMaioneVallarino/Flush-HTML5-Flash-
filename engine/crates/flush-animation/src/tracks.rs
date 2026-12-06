use crate::{Time,AnimationError};
use flush_types::{EntityId,TrackId,KeyframeId,Vec2,PropertyValue};
use std::collections::BTreeSet;
pub const MAX_KEYS_PER_TRACK:usize=4096;
pub const MAX_TRACKS_PER_SCENE:usize=1024;
pub const MAX_KEYS_PER_SCENE:usize=32768;
#[cfg_attr(feature="serde",derive(serde::Serialize,serde::Deserialize))]
#[derive(Debug,Clone,Copy,PartialEq,Eq,PartialOrd,Ord)]
pub enum Channel { Position, Opacity }
#[cfg_attr(feature="serde",derive(serde::Serialize,serde::Deserialize))]
#[derive(Debug,Clone,Copy,PartialEq)]
pub enum Value { Position(Vec2), Opacity(f64) }
impl Channel {pub fn property(self)->&'static str{match self{Self::Position=>"transform.position",Self::Opacity=>"appearance.opacity"}}}
impl Value {
 pub fn valid_for(self,channel:Channel)->bool{match (self,channel){(Self::Position(v),Channel::Position)=>v.is_finite()&&v.x.abs()<=1e9&&v.y.abs()<=1e9,(Self::Opacity(v),Channel::Opacity)=>(0.0..=1.0).contains(&v),_=>false}}
 pub fn property_value(self)->PropertyValue{match self{Self::Position(v)=>PropertyValue::Vec2(v),Self::Opacity(v)=>PropertyValue::Scalar(v)}}
}
#[cfg_attr(feature="serde",derive(serde::Serialize,serde::Deserialize))]
#[derive(Debug,Clone,Copy,PartialEq,Eq)]
pub enum Interpolation { Step, Linear }
#[cfg_attr(feature="serde",derive(serde::Serialize,serde::Deserialize))]
#[cfg_attr(feature="serde",serde(deny_unknown_fields))]
#[derive(Debug,Clone,PartialEq)]
pub struct Keyframe{pub id:KeyframeId,pub time:Time,pub value:Value,pub interpolation:Interpolation}
#[cfg_attr(feature="serde",derive(serde::Serialize,serde::Deserialize))]
#[cfg_attr(feature="serde",serde(deny_unknown_fields))]
#[derive(Debug,Clone,PartialEq)]
pub struct Track{pub id:TrackId,pub entity:EntityId,pub channel:Channel,pub keys:Vec<Keyframe>}
impl Track {
 pub fn validate(&self)->Result<(),AnimationError>{if self.keys.len()>MAX_KEYS_PER_TRACK{return Err(AnimationError::BudgetExceeded)}let mut ids=BTreeSet::new();let mut previous=None;for k in &self.keys{if !k.time.valid(){return Err(AnimationError::InvalidTime)}if !k.value.valid_for(self.channel){return Err(AnimationError::InvalidValue)}if !ids.insert(k.id){return Err(AnimationError::DuplicateIdentity)}if previous.is_some_and(|p|p>=k.time){return Err(AnimationError::DuplicateTime)}previous=Some(k.time);}Ok(())}
 pub fn insert(&mut self,key:Keyframe)->Result<(),AnimationError>{if self.keys.len()>=MAX_KEYS_PER_TRACK{return Err(AnimationError::BudgetExceeded)}if !key.time.valid(){return Err(AnimationError::InvalidTime)}if !key.value.valid_for(self.channel){return Err(AnimationError::InvalidValue)}if self.keys.iter().any(|k|k.id==key.id){return Err(AnimationError::DuplicateIdentity)}let i=self.keys.binary_search_by_key(&key.time,|k|k.time).err().ok_or(AnimationError::DuplicateTime)?;self.keys.insert(i,key);Ok(())}
 pub fn remove(&mut self,id:KeyframeId)->Result<(),AnimationError>{let i=self.keys.iter().position(|k|k.id==id).ok_or(AnimationError::MissingKey)?;self.keys.remove(i);Ok(())}
 pub fn edit(&mut self,id:KeyframeId,time:Option<Time>,value:Option<Value>,interpolation:Option<Interpolation>)->Result<(),AnimationError>{let mut next=self.clone();let mut k=next.keys.iter().find(|k|k.id==id).cloned().ok_or(AnimationError::MissingKey)?;next.remove(id)?;if let Some(t)=time{k.time=t}if let Some(v)=value{k.value=v}if let Some(i)=interpolation{k.interpolation=i}next.insert(k)?;*self=next;Ok(())}
}
