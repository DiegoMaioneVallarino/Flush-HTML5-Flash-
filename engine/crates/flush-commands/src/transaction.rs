use flush_document::{Project,SceneSettings,Entity,Appearance};
use flush_geometry::Rectangle;
use flush_types::{LayerId,TrackId,KeyframeId};
use flush_animation::{Channel,Track,Time,Value,Interpolation};
use flush_types::{CompositionId,EntityAddress,EntityId,Paint,StrokeSpec,BlendMode,PropertyValue,Vec2};
use crate::CommandError;
use std::collections::BTreeSet;

pub const MAX_EDITS:usize=128;
pub const MAX_PATCHES:usize=1024;
#[derive(Debug,Clone,Copy,PartialEq,Eq)]
pub enum Space { Scene, Parent, Local }
/// Only implemented typed document edits. No arbitrary property path or unknown payload.
#[derive(Debug,Clone,PartialEq)]
pub enum Edit {
    CreateTrack{composition:CompositionId,entity:EntityId,channel:Channel},
    RemoveTrack{composition:CompositionId,track:TrackId},
    CreateKey{composition:CompositionId,track:TrackId,time:Time,value:Value},
    RemoveKey{composition:CompositionId,track:TrackId,key:KeyframeId},
    MoveKey{composition:CompositionId,track:TrackId,key:KeyframeId,time:Time},
    KeyValue{composition:CompositionId,track:TrackId,key:KeyframeId,value:Value},
    KeyInterpolation{composition:CompositionId,track:TrackId,key:KeyframeId,interpolation:Interpolation},
    Group {targets:Vec<EntityAddress>,name:String},
    Ungroup {targets:Vec<EntityAddress>},
    Reparent {targets:Vec<EntityAddress>,parent:Option<EntityAddress>},
    SplitPath {composition:CompositionId,entity:EntityId,segment:flush_types::SegmentId,t:f64},
    MoveVertex {composition:CompositionId,entity:EntityId,vertex:flush_types::VertexId,position:Vec2},
    MoveTangent {composition:CompositionId,entity:EntityId,vertex:flush_types::VertexId,outgoing:bool,position:Vec2,smooth:bool},
    CreatePath {composition:CompositionId,layer:LayerId,anchors:Vec<crate::PenAnchor>,closed:bool,appearance:Appearance},
    CreatePrimitive {composition:CompositionId,layer:LayerId,origin:Vec2,primitive:flush_geometry::ParametricShape,appearance:Appearance},
    EraseDisk {composition:CompositionId,entity:EntityId,center:Vec2,radius:f64},
    KnifeCut {composition:CompositionId,entity:EntityId,start:Vec2,end:Vec2},
    FillRegion {composition:CompositionId,layer:LayerId,point:Vec2,fill:Paint,gap_tolerance:f64},
    ConvertPrimitive {composition:CompositionId,entity:EntityId},
    CreateRectangle {composition:CompositionId,layer:LayerId,origin:Vec2,rectangle:Rectangle,appearance:Appearance},
    Configure { composition:CompositionId, settings:SceneSettings },
    Rotate {targets:Vec<EntityAddress>,angle:f64,pivot:Vec2,space:Space},
    Scale {targets:Vec<EntityAddress>,factors:Vec2,pivot:Vec2,space:Space},
    Skew {targets:Vec<EntityAddress>,angles:Vec2,pivot:Vec2,space:Space},
    Pivot {targets:Vec<EntityAddress>,pivot:Vec2,space:Space,preserve_appearance:bool},
    Translate { targets:Vec<EntityAddress>, delta:Vec2, space:Space },
    Fill { targets:Vec<EntityAddress>, fill:Paint },
    Gradient {target:EntityAddress,channel:String,gradient:flush_types::GradientSpec},
    WidthProfile {target:EntityAddress,profile:Vec<flush_geometry::WidthSample>},
    Stroke { targets:Vec<EntityAddress>, stroke:StrokeSpec },
    Opacity { targets:Vec<EntityAddress>, opacity:f64 },
    Blending { targets:Vec<EntityAddress>, mode:BlendMode },
}
impl Edit {
    pub fn id(&self)->&'static str { match self { Self::CreateTrack{..}|Self::RemoveTrack{..}=>"TIM-013",Self::CreateKey{..}=>"ANI-001",Self::RemoveKey{..}=>"ANI-002",Self::MoveKey{..}=>"ANI-003",Self::KeyValue{..}=>"ANI-004",Self::KeyInterpolation{..}=>"ANI-007",Self::Group{..}=>"HIE-002",Self::Ungroup{..}=>"HIE-003",Self::Reparent{..}=>"TRF-011",Self::SplitPath{..}=>"VEC-004",Self::MoveVertex{..}=>"VEC-006",Self::MoveTangent{..}=>"VEC-007",Self::CreatePath{..}=>"VEC-001",Self::CreateRectangle{..}|Self::CreatePrimitive{..}=>"VEC-003",Self::KnifeCut{..}=>"VEC-009",Self::EraseDisk{..}=>"VEC-015",Self::FillRegion{..}=>"VEC-016",Self::ConvertPrimitive{..}=>"VEC-017", Self::Configure{..}=>"DOC-008",Self::Translate{..}=>"TRF-001",Self::Rotate{..}=>"TRF-002",Self::Scale{..}=>"TRF-003",Self::Skew{..}=>"TRF-004",Self::Pivot{..}=>"TRF-005",Self::Fill{..}=>"APP-001",Self::Stroke{..}=>"APP-002",Self::Gradient{..}=>"APP-004",Self::WidthProfile{..}=>"APP-003",Self::Opacity{..}=>"APP-005",Self::Blending{..}=>"APP-006" } }
}
#[derive(Debug,Clone,Copy,PartialEq,Eq,PartialOrd,Ord)]
pub enum Invalidation { Composition, WorldBounds, Material, GeometryMaterial }
#[derive(Debug,Clone,PartialEq,Eq,Default)]
pub struct ChangeSet { pub compositions:BTreeSet<CompositionId>,pub entities:BTreeSet<(CompositionId,EntityId)>,pub invalidations:BTreeSet<Invalidation> }
#[derive(Debug,Clone,PartialEq)]
pub(crate) enum Patch {
    Track{composition:CompositionId,id:TrackId,before:Option<Track>,after:Option<Track>},
    Transform {composition:CompositionId,entity:EntityId,before:flush_math::Transform,after:flush_math::Transform},
    Hierarchy {composition:CompositionId,entities:Vec<(EntityId,Option<Entity>,Option<Entity>)>,layers:Vec<(LayerId,Option<flush_document::Layer>,Option<flush_document::Layer>)>},
    InsertRoot {composition:CompositionId,entity:Entity,index:usize},
    Property { composition:CompositionId, entity:EntityId, key:&'static str, before:PropertyValue, after:PropertyValue, invalidation:Invalidation },
    Settings { composition:CompositionId, before:SceneSettings, after:SceneSettings },
}
impl Patch {
    fn apply(&self,p:&mut Project,forward:bool)->Result<(),CommandError> {
        match self {
            Self::Track{composition,id,before,after}=>{let (expected,next)=if forward{(before,after)}else{(after,before)};let mut s=p.snapshot();let c=s.compositions.get_mut(composition).ok_or(flush_document::DocumentError::MissingComposition)?;if c.tracks.get(id)!=expected.as_ref(){return Err(CommandError::InvalidPayload)}if let Some(t)=next{c.tracks.insert(*id,t.clone());}else{c.tracks.remove(id);}*p=Project::from_snapshot(s)?;},
            Self::Transform{composition,entity,before,after}=>p.set_transform(*composition,*entity,if forward{*after}else{*before})?,
            Self::Hierarchy{composition,entities,layers}=>{let mut snapshot=p.snapshot();let c=snapshot.compositions.get_mut(composition).ok_or(flush_document::DocumentError::MissingComposition)?;for (id,a,b) in entities{let (expected,next)=if forward{(a,b)}else{(b,a)};if c.entities.get(id)!=expected.as_ref(){return Err(CommandError::InvalidPayload)}if let Some(e)=next{c.entities.insert(*id,e.clone());}else{c.entities.remove(id);}}for (id,a,b) in layers{let (expected,next)=if forward{(a,b)}else{(b,a)};if c.layers.get(id)!=expected.as_ref(){return Err(CommandError::InvalidPayload)}if let Some(l)=next{c.layers.insert(*id,l.clone());}else{c.layers.remove(id);}}*p=Project::from_snapshot(snapshot)?;},
            Self::InsertRoot{composition,entity,index}=>if forward{p.restore_inserted_root(*composition,entity,*index)?}else{p.remove_inserted_root(*composition,entity,*index)?},
            Self::Property{composition,entity,key,before,after,..}=>p.set_property(*composition,*entity,key,if forward {after.clone()} else {before.clone()})?,
            Self::Settings{composition,before,after}=>p.configure_scene(*composition,if forward {*after} else {*before})?,
        }
        Ok(())
    }
    fn record(&self,set:&mut ChangeSet) { match self {
        Self::Track{composition,before,after,..}=>{set.compositions.insert(*composition);if let Some(t)=before.as_ref().or(after.as_ref()){set.entities.insert((*composition,t.entity));}set.invalidations.insert(Invalidation::Composition);set.invalidations.insert(Invalidation::WorldBounds);},
        Self::Transform{composition,entity,..}=>{set.compositions.insert(*composition);set.entities.insert((*composition,*entity));set.invalidations.insert(Invalidation::WorldBounds);},
        Self::Hierarchy{composition,entities,..}=>{set.compositions.insert(*composition);for (id,_,_) in entities{set.entities.insert((*composition,*id));}set.invalidations.insert(Invalidation::GeometryMaterial);set.invalidations.insert(Invalidation::Composition);set.invalidations.insert(Invalidation::WorldBounds);},
        Self::InsertRoot{composition,entity,..}=>{set.compositions.insert(*composition);set.entities.insert((*composition,entity.id));set.invalidations.insert(Invalidation::GeometryMaterial);set.invalidations.insert(Invalidation::WorldBounds);},
        Self::Property{composition,entity,invalidation,..}=>{set.compositions.insert(*composition);set.entities.insert((*composition,*entity));set.invalidations.insert(*invalidation);},
        Self::Settings{composition,..}=>{set.compositions.insert(*composition);set.invalidations.insert(Invalidation::Composition);},
    }}
}
pub(crate) fn changes(patches:&[Patch])->ChangeSet {let mut result=ChangeSet::default();for p in patches {p.record(&mut result);}result}
pub(crate) fn replay(p:&mut Project,patches:&[Patch],forward:bool)->Result<(),CommandError> {
    if forward {for patch in patches {patch.apply(p,true)?;}} else {for patch in patches.iter().rev() {patch.apply(p,false)?;}} Ok(())
}
pub(crate) fn property(p:&mut Project,patches:&mut Vec<Patch>,composition:CompositionId,entity:EntityId,key:&'static str,before:PropertyValue,after:PropertyValue,invalidation:Invalidation)->Result<(),CommandError> {
    // Always validate permission to mutate, including no-op targets (locks, ranges).
    p.set_property(composition,entity,key,after.clone())?;
    if before!=after {if patches.len()>=MAX_PATCHES{return Err(CommandError::BudgetExceeded);}patches.push(Patch::Property{composition,entity,key,before,after,invalidation});} Ok(())
}
pub(crate) enum HierarchyEdit<'a>{Group(&'a str),Ungroup,Reparent(Option<&'a EntityAddress>)}
pub(crate) fn stage(project:&Project,edits:&[Edit])->Result<(Project,Vec<Patch>),CommandError> {
    if edits.is_empty()||edits.len()>MAX_EDITS{return Err(CommandError::InvalidPayload);}
    let mut candidate=project.clone();let mut patches=vec![];
    for edit in edits {
        if let Edit::Group{targets,..}|Edit::Ungroup{targets}|Edit::Reparent{targets,..}=edit {for t in targets{if !candidate.composition(t.root)?.tracks.is_empty(){return Err(CommandError::Unsupported)}}}
        match edit {
            Edit::CreateTrack{composition,entity,channel}=>crate::tim::create(&mut candidate,&mut patches,*composition,*entity,*channel)?,
            Edit::RemoveTrack{composition,track}=>crate::tim::remove(&mut candidate,&mut patches,*composition,*track)?,
            Edit::CreateKey{..}|Edit::RemoveKey{..}|Edit::MoveKey{..}|Edit::KeyValue{..}|Edit::KeyInterpolation{..}=>crate::ani::apply(&mut candidate,&mut patches,edit)?,
            Edit::Group{targets,name}=>crate::hie::apply(&mut candidate,&mut patches,targets,HierarchyEdit::Group(name))?,
            Edit::Ungroup{targets}=>crate::hie::apply(&mut candidate,&mut patches,targets,HierarchyEdit::Ungroup)?,
            Edit::Reparent{targets,parent}=>crate::hie::apply(&mut candidate,&mut patches,targets,HierarchyEdit::Reparent(parent.as_ref()))?,
            Edit::SplitPath{..}|Edit::MoveVertex{..}|Edit::MoveTangent{..}=>crate::vec::edit_path(&mut candidate,&mut patches,edit)?,
            Edit::CreatePath{composition,layer,anchors,closed,appearance}=>crate::vec::create_path(&mut candidate,&mut patches,*composition,*layer,anchors,*closed,*appearance)?,
            Edit::CreatePrimitive{composition,layer,origin,primitive,appearance}=>crate::vec::create_primitive(&mut candidate,&mut patches,*composition,*layer,*origin,*primitive,*appearance)?,
            Edit::EraseDisk{composition,entity,center,radius}=>crate::vec::erase_disk(&mut candidate,&mut patches,*composition,*entity,*center,*radius)?,
            Edit::KnifeCut{composition,entity,start,end}=>crate::vec::knife_cut(&mut candidate,&mut patches,*composition,*entity,*start,*end)?,
            Edit::FillRegion{composition,layer,point,fill,gap_tolerance}=>crate::vec::fill_region(&mut candidate,&mut patches,*composition,*layer,*point,*fill,*gap_tolerance)?,
            Edit::ConvertPrimitive{composition,entity}=>crate::vec::convert_primitive(&mut candidate,&mut patches,*composition,*entity)?,
            Edit::CreateRectangle{composition,layer,origin,rectangle,appearance}=>crate::vec::create(&mut candidate,&mut patches,*composition,*layer,*origin,*rectangle,*appearance)?,
            Edit::Configure{composition,settings}=>crate::doc::configure(&mut candidate,&mut patches,*composition,*settings)?,
            Edit::Translate{targets,delta,space}=>crate::trf::translate(&mut candidate,&mut patches,targets,*delta,*space)?,
            Edit::Rotate{..}|Edit::Scale{..}|Edit::Skew{..}|Edit::Pivot{..}=>crate::trf::transform(&mut candidate,&mut patches,edit)?,
            Edit::Gradient{target,channel,gradient}=>crate::app::gradient(&mut candidate,&mut patches,target,channel,*gradient)?,
            Edit::WidthProfile{target,profile}=>crate::app::width_profile(&mut candidate,&mut patches,target,profile)?,
            _=>crate::app::appearance(&mut candidate,&mut patches,edit)?,
        }
    }
    candidate.validate()?;
    if candidate==*project {patches.clear();}
    Ok((candidate,patches))
}
/// Instance paths need symbol evaluation; reject rather than editing the definition accidentally.
pub(crate) fn targets(p:&Project,targets:&[EntityAddress])->Result<Vec<(CompositionId,EntityId)>,CommandError> {
    if targets.is_empty()||targets.len()>MAX_PATCHES{return Err(CommandError::InvalidPayload);}
    let mut seen=BTreeSet::new();let mut result=Vec::with_capacity(targets.len());
    let root=targets[0].root;
    for t in targets {
        if !t.instance_path.is_empty(){return Err(CommandError::Unsupported);}
        if t.root!=root||!seen.insert((t.root,t.entity)){return Err(CommandError::InvalidPayload);}
        p.entity(t.root,t.entity)?;result.push((t.root,t.entity));
    }
    Ok(result)
}
