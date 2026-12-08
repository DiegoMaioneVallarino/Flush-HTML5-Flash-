//! Experimental v1 JSON wire. Not the desktop IPC decision. IDs and counters
//! are strings to preserve full precision; access is supplied by the host.
use crate::*;
use flush_commands::{Access,Command,CommandError,Edit,Envelope,Outcome,Space};
use flush_types::{CompositionId,EntityId,InstanceId,ProjectId,Vec2,Paint,StrokeSpec,BlendMode,EntityAddress};
use flush_document::{SceneSettings,PositiveRational};
use serde::Deserialize;
use flush_animation::{Time,Channel,Value as AnimatedValue,Interpolation};
use flush_types::{TrackId,KeyframeId};
use serde_json::{Value,json};
pub const PROTOCOL:u32=1;
// Parse the outer object explicitly: flatten + deny_unknown_fields is not used.
#[derive(Deserialize)]#[serde(deny_unknown_fields)]
struct Frame { protocol:u32, request_id:String, session:Option<String>, body:Operation }
#[derive(Deserialize)]#[serde(tag="op",rename_all="snake_case",deny_unknown_fields)]
enum Operation { Hello, Save{expected_revision:String}, Query{query:WireQuery}, Events{after:String}, Dispatch{project:ProjectId,expected_revision:String,command:WireCommand} }
#[derive(Deserialize)]#[serde(tag="kind",rename_all="snake_case",deny_unknown_fields)]
enum WireQuery {Tracks{composition:CompositionId,offset:usize,limit:usize},GeometryAt{composition:CompositionId,time:Time},Geometry{composition:CompositionId},Summary,Layers{composition:CompositionId,offset:usize,limit:usize},Entities{composition:CompositionId,offset:usize,limit:usize},Inspector{composition:CompositionId,entity:EntityId},History}
impl From<WireQuery> for Query {fn from(q:WireQuery)->Self{match q{WireQuery::Tracks{composition,offset,limit}=>Self::Tracks{composition,offset,limit},WireQuery::GeometryAt{composition,time}=>Self::GeometryAt{composition,time},WireQuery::Geometry{composition}=>Self::Geometry{composition},WireQuery::Summary=>Self::Summary,WireQuery::Layers{composition,offset,limit}=>Self::Layers{composition,offset,limit},WireQuery::Entities{composition,offset,limit}=>Self::Entities{composition,offset,limit},WireQuery::Inspector{composition,entity}=>Self::Inspector{composition,entity},WireQuery::History=>Self::History}}}
#[derive(Deserialize)]#[serde(deny_unknown_fields)]
struct Target {root:CompositionId,entity:EntityId,instance_path:Vec<InstanceId>}
fn targets(t:Vec<Target>)->Vec<EntityAddress>{t.into_iter().map(|t|EntityAddress{root:t.root,entity:t.entity,instance_path:t.instance_path}).collect()}
#[derive(Deserialize)]#[serde(deny_unknown_fields)]struct WireAnchor{position:Vec2,incoming:Vec2,outgoing:Vec2}
#[derive(Deserialize)]#[serde(rename_all="snake_case")]enum WireSpace{Scene,Parent,Local}
#[derive(Deserialize)]#[serde(tag="id",deny_unknown_fields)]
enum WireCommand {
    #[serde(rename="VEC-004")] SplitPath{composition:CompositionId,entity:EntityId,segment:flush_types::SegmentId,t:f64},
    #[serde(rename="VEC-006")] MoveVertex{composition:CompositionId,entity:EntityId,vertex:flush_types::VertexId,position:Vec2},
    #[serde(rename="VEC-007")] MoveTangent{composition:CompositionId,entity:EntityId,vertex:flush_types::VertexId,outgoing:bool,position:Vec2,smooth:bool},
    #[serde(rename="VEC-001")] Path{composition:CompositionId,layer:flush_types::LayerId,anchors:Vec<WireAnchor>,closed:bool,appearance:flush_document::Appearance},
    #[serde(rename="TIM-013")] Track{composition:CompositionId,action:TrackAction},
    #[serde(rename="ANI-001")] CreateKey{composition:CompositionId,track:TrackId,time:Time,value:AnimatedValue},
    #[serde(rename="ANI-002")] RemoveKey{composition:CompositionId,track:TrackId,key:KeyframeId},
    #[serde(rename="ANI-003")] MoveKey{composition:CompositionId,track:TrackId,key:KeyframeId,time:Time},
    #[serde(rename="ANI-004")] KeyValue{composition:CompositionId,track:TrackId,key:KeyframeId,value:AnimatedValue},
    #[serde(rename="ANI-007")] KeyInterpolation{composition:CompositionId,track:TrackId,key:KeyframeId,interpolation:Interpolation},
    #[serde(rename="HIE-002")] Group{targets:Vec<Target>,name:String},
    #[serde(rename="HIE-003")] Ungroup{targets:Vec<Target>},
    #[serde(rename="TRF-011")] Reparent{targets:Vec<Target>,parent:Option<Target>,#[serde(rename="preserveWorld")] preserve_world:bool},
    #[serde(rename="VEC-003")] Rectangle{composition:CompositionId,layer:flush_types::LayerId,origin:Vec2,width:f64,height:f64,radii:[f64;4],#[serde(default)] shape:Option<flush_geometry::ShapeKind>,appearance:flush_document::Appearance},
    #[serde(rename="VEC-015")] EraseDisk{composition:CompositionId,entity:flush_types::EntityId,center:Vec2,radius:f64},
    #[serde(rename="VEC-009")] KnifeCut{composition:CompositionId,entity:flush_types::EntityId,start:Vec2,end:Vec2},
    #[serde(rename="VEC-016")] FillRegion{composition:CompositionId,layer:flush_types::LayerId,point:Vec2,fill:flush_types::Paint,gap_tolerance:f64},
    #[serde(rename="VEC-017")] ConvertPrimitive{composition:CompositionId,entity:EntityId},
    #[serde(rename="DOC-008")] Configure{composition:CompositionId,width:u32,height:u32,fps_n:String,fps_d:String,frames:String},
    #[serde(rename="DOC-009")] Validate,
    #[serde(rename="EDT-001")] Undo,
    #[serde(rename="EDT-002")] Redo,
    #[serde(rename="EDT-010")] Navigate{entry_id:String},
    #[serde(rename="TRF-002")] Rotate{targets:Vec<Target>,angle:f64,pivot:Vec2,space:WireSpace},
    #[serde(rename="TRF-003")] Scale{targets:Vec<Target>,factors:Vec2,pivot:Vec2,space:WireSpace},
    #[serde(rename="TRF-004")] Skew{targets:Vec<Target>,angles:Vec2,pivot:Vec2,space:WireSpace},
    #[serde(rename="TRF-005")] Pivot{targets:Vec<Target>,pivot:Vec2,space:WireSpace,#[serde(rename="preserveAppearance")] preserve_appearance:bool},
    #[serde(rename="TRF-001")] Translate{targets:Vec<Target>,delta:Vec2,space:WireSpace},
    #[serde(rename="APP-001")] Fill{targets:Vec<Target>,fill:Paint},
    #[serde(rename="APP-004")] Gradient{target:Target,channel:String,gradient:flush_types::GradientSpec},
    #[serde(rename="APP-003")] WidthProfile{target:Target,profile:Vec<flush_geometry::WidthSample>},
    #[serde(rename="APP-002")] Stroke{targets:Vec<Target>,stroke:StrokeSpec},
    #[serde(rename="APP-005")] Opacity{targets:Vec<Target>,opacity:f64},
    #[serde(rename="APP-006")] Blending{targets:Vec<Target>,mode:BlendMode},
}
#[derive(Deserialize)]#[serde(tag="kind",rename_all="snake_case",deny_unknown_fields)]
enum TrackAction{Create{entity:EntityId,channel:Channel},Remove{track:TrackId}}
fn decimal(s:&str)->Result<u64,SessionError>{if s.is_empty()||s.len()>20||!s.bytes().all(|c|c.is_ascii_digit()){return Err(SessionError::InvalidQuery);}s.parse().map_err(|_|SessionError::InvalidQuery)}
fn hex(s:&str)->Option<u128>{if s.len()!=32||!s.bytes().all(|c|c.is_ascii_hexdigit()){return None;}u128::from_str_radix(s,16).ok().filter(|x|*x!=0)}
fn space_value(s:WireSpace)->Space{match s{WireSpace::Scene=>Space::Scene,WireSpace::Parent=>Space::Parent,WireSpace::Local=>Space::Local}}
impl WireCommand {
    fn convert(self,project:ProjectId)->Result<Command,SessionError>{Ok(match self{
        Self::Track{composition,action}=>Command::Edit(match action{TrackAction::Create{entity,channel}=>Edit::CreateTrack{composition,entity,channel},TrackAction::Remove{track}=>Edit::RemoveTrack{composition,track}}),
        Self::CreateKey{composition,track,time,value}=>Command::Edit(Edit::CreateKey{composition,track,time,value}),
        Self::RemoveKey{composition,track,key}=>Command::Edit(Edit::RemoveKey{composition,track,key}),
        Self::MoveKey{composition,track,key,time}=>Command::Edit(Edit::MoveKey{composition,track,key,time}),
        Self::KeyValue{composition,track,key,value}=>Command::Edit(Edit::KeyValue{composition,track,key,value}),
        Self::KeyInterpolation{composition,track,key,interpolation}=>Command::Edit(Edit::KeyInterpolation{composition,track,key,interpolation}),
        Self::Group{targets:t,name}=>Command::Edit(Edit::Group{targets:targets(t),name}),
        Self::Ungroup{targets:t}=>Command::Edit(Edit::Ungroup{targets:targets(t)}),
        Self::Reparent{targets:t,parent,preserve_world}=>{if !preserve_world{return Err(CommandError::Unsupported.into())}Command::Edit(Edit::Reparent{targets:targets(t),parent:parent.map(|a|EntityAddress{root:a.root,entity:a.entity,instance_path:a.instance_path})})},
        Self::SplitPath{composition,entity,segment,t}=>Command::Edit(Edit::SplitPath{composition,entity,segment,t}),
        Self::MoveVertex{composition,entity,vertex,position}=>Command::Edit(Edit::MoveVertex{composition,entity,vertex,position}),
        Self::MoveTangent{composition,entity,vertex,outgoing,position,smooth}=>Command::Edit(Edit::MoveTangent{composition,entity,vertex,outgoing,position,smooth}),
        Self::Path{composition,layer,anchors,closed,appearance}=>Command::Edit(Edit::CreatePath{composition,layer,anchors:anchors.into_iter().map(|a|flush_commands::PenAnchor{position:a.position,incoming:a.incoming,outgoing:a.outgoing}).collect(),closed,appearance}),
        Self::Rectangle{composition,layer,origin,width,height,radii,shape,appearance}=>Command::Edit(if let Some(shape)=shape{if radii!=[0.;4]{return Err(CommandError::InvalidPayload.into())}Edit::CreatePrimitive{composition,layer,origin,primitive:flush_geometry::ParametricShape{width,height,shape},appearance}}else{Edit::CreateRectangle{composition,layer,origin,rectangle:flush_geometry::Rectangle{width,height,radii},appearance}}),
        Self::EraseDisk{composition,entity,center,radius}=>Command::Edit(Edit::EraseDisk{composition,entity,center,radius}),
        Self::KnifeCut{composition,entity,start,end}=>Command::Edit(Edit::KnifeCut{composition,entity,start,end}),
        Self::FillRegion{composition,layer,point,fill,gap_tolerance}=>Command::Edit(Edit::FillRegion{composition,layer,point,fill,gap_tolerance}),
        Self::ConvertPrimitive{composition,entity}=>Command::Edit(Edit::ConvertPrimitive{composition,entity}),
        Self::Configure{composition,width,height,fps_n,fps_d,frames}=>{let fps=PositiveRational::new(decimal(&fps_n)?,decimal(&fps_d)?).map_err(CommandError::Document)?;let settings=SceneSettings::from_frames(width,height,fps,decimal(&frames)?).map_err(CommandError::Document)?;Command::Edit(Edit::Configure{composition,settings})},
        Self::Validate=>Command::Validate{project_id:project},Self::Undo=>Command::Undo,Self::Redo=>Command::Redo,Self::Navigate{entry_id}=>Command::NavigateHistory{entry_id:decimal(&entry_id)?},
        Self::Rotate{targets:t,angle,pivot,space}=>Command::Edit(Edit::Rotate{targets:targets(t),angle,pivot,space:space_value(space)}),
        Self::Scale{targets:t,factors,pivot,space}=>Command::Edit(Edit::Scale{targets:targets(t),factors,pivot,space:space_value(space)}),
        Self::Skew{targets:t,angles,pivot,space}=>Command::Edit(Edit::Skew{targets:targets(t),angles,pivot,space:space_value(space)}),
        Self::Pivot{targets:t,pivot,space,preserve_appearance}=>Command::Edit(Edit::Pivot{targets:targets(t),pivot,space:space_value(space),preserve_appearance}),
        Self::Translate{targets:t,delta,space}=>Command::Edit(Edit::Translate{targets:targets(t),delta,space:match space{WireSpace::Scene=>Space::Scene,WireSpace::Parent=>Space::Parent,WireSpace::Local=>Space::Local}}),
        Self::Fill{targets:t,fill}=>Command::Edit(Edit::Fill{targets:targets(t),fill}),Self::Stroke{targets:t,stroke}=>Command::Edit(Edit::Stroke{targets:targets(t),stroke}),Self::Gradient{target:t,channel,gradient}=>Command::Edit(Edit::Gradient{target:EntityAddress{root:t.root,entity:t.entity,instance_path:t.instance_path},channel,gradient}),Self::WidthProfile{target:t,profile}=>Command::Edit(Edit::WidthProfile{target:EntityAddress{root:t.root,entity:t.entity,instance_path:t.instance_path},profile}),Self::Opacity{targets:t,opacity}=>Command::Edit(Edit::Opacity{targets:targets(t),opacity}),Self::Blending{targets:t,mode}=>Command::Edit(Edit::Blending{targets:targets(t),mode}),
    })}
}
fn outcome(o:&Outcome)->Value{json!({"command_id":o.command_id,"revision":o.revision.to_string(),"kind":format!("{:?}",o.kind),"history_cursor":o.history_cursor,"changes":{"compositions":o.changes.compositions,"entities":o.changes.entities,"invalidations":o.changes.invalidations.iter().map(|i|format!("{i:?}")).collect::<Vec<_>>()}})}
fn row(e:&EntityRow)->Value{json!({"id":e.id,"name":e.name,"kind":e.kind,"layer":e.layer,"parent":e.parent,"locked":e.locked,"visible":e.visible,"sibling_index":e.sibling_index})}
fn projection(p:Projection)->Value{let data=match p.data{
    Data::Tracks{total,rows}=>json!({"kind":"tracks","total":total,"rows":rows}),
    Data::Geometry{rows}=>json!({"kind":"geometry","rows":rows.iter().map(|r|json!({"kind":r.kind,"topology":r.topology,"primitive":r.primitive,"width_profile":r.width_profile,"width_outline":r.width_outline,"fill_rule":r.fill_rule,"bounds_origin":r.bounds_origin,"id":r.id,"name":r.name,"layer":r.layer,"locked":r.locked,"width":r.width,"height":r.height,"radii":r.radii,"position":r.position,"pivot":r.pivot,"path":r.path,"matrix":r.matrix,"appearance":r.appearance})).collect::<Vec<_>>()}),
    Data::Summary{name,scenes}=>json!({"kind":"summary","name":name,"scenes":scenes.iter().map(|s|json!({"id":s.id,"name":s.name,"settings":s.settings})).collect::<Vec<_>>()}),
    Data::Layers{total,rows}=>json!({"kind":"layers","total":total,"rows":rows.iter().map(|l|json!({"id":l.id,"name":l.name,"kind":l.kind,"parent":l.parent,"visible":l.visible,"locked":l.locked,"solo":l.solo,"sibling_index":l.sibling_index})).collect::<Vec<_>>()}),
    Data::Entities{total,rows}=>json!({"kind":"entities","total":total,"rows":rows.iter().map(row).collect::<Vec<_>>()}),
    Data::Inspector{row:e,transform,appearance}=>json!({"kind":"inspector","row":row(&e),"transform":transform,"appearance":appearance}),
    Data::History{cursor,rows}=>json!({"kind":"history","cursor":cursor,"rows":rows.iter().map(|h|json!({"id":h.id.to_string(),"label":h.label,"commands":h.commands,"patch_count":h.patch_count})).collect::<Vec<_>>()}),
};json!({"project":p.project,"revision":p.revision.to_string(),"data":data})}
fn error(e:SessionError)->Value{let code=match &e{SessionError::WrongSession=>"wrong_session",SessionError::ReadDenied=>"permission_denied",SessionError::FutureRevision=>"future_revision",SessionError::InvalidQuery=>"invalid_query",SessionError::Persistence(_)=>"persistence_error",SessionError::Command(c)=>match c{CommandError::StaleRevision{..}=>"stale_revision",CommandError::WrongProject=>"wrong_project",CommandError::PermissionDenied=>"permission_denied",CommandError::WrongContext=>"wrong_context",CommandError::InvalidPayload=>"invalid_payload",CommandError::Unsupported=>"unsupported",CommandError::BudgetExceeded=>"budget_exceeded",_=>"command_rejected"}};json!({"code":code,"message":format!("{e:?}")})}
/// Path and fingerprint belong exclusively to the host, never to browser input.
pub struct Storage { pub path:std::path::PathBuf, pub fingerprint:Option<String> }
fn run(s:&mut Session,f:Frame,access:Access,storage:Option<&mut Storage>)->Result<Value,SessionError>{
    let req=hex(&f.request_id).ok_or(SessionError::InvalidQuery)?;
    if matches!(&f.body,Operation::Hello){if f.session.is_some(){return Err(SessionError::WrongSession);}if !access.read_document{return Err(SessionError::ReadDenied);}return Ok(json!({"kind":"hello","project":s.project_id(),"revision":s.revision().to_string(),"persistent":storage.is_some()}));}
    let id=f.session.as_deref().and_then(hex).ok_or(SessionError::WrongSession)?;
    match f.body{
        Operation::Hello=>unreachable!(),
        Operation::Save{expected_revision}=>{
            if id!=s.id(){return Err(SessionError::WrongSession);}
            if !access.read_document||!access.edit_document{return Err(SessionError::ReadDenied);}
            let expected=decimal(&expected_revision)?;if expected!=s.revision(){return Err(SessionError::Command(CommandError::StaleRevision{expected,actual:s.revision()}));}
            let storage=storage.ok_or(SessionError::Persistence("no project file configured".into()))?;
            let hash=flush_io::archive::save(&storage.path,s.project_for_save(),storage.fingerprint.as_deref()).map_err(|e|SessionError::Persistence(e.to_string()))?;
            storage.fingerprint=Some(hash);Ok(json!({"kind":"saved","revision":s.revision().to_string()}))
        },
        Operation::Query{query}=>Ok(json!({"kind":"projection","projection":projection(s.query(id,query.into(),access)?)})),
        Operation::Events{after}=>Ok(match s.events_since(id,decimal(&after)?,access)?{EventBatch::Resync{revision}=>json!({"kind":"resync","revision":revision.to_string()}),EventBatch::Changes{revision,events}=>json!({"kind":"events","revision":revision.to_string(),"events":events.iter().map(|e|outcome(&e.outcome)).collect::<Vec<_>>()})}),
        Operation::Dispatch{project,expected_revision,command}=>{let envelope=Envelope{request_id:req,project_id:project,expected_revision:decimal(&expected_revision)?,command:command.convert(project)?};Ok(json!({"kind":"outcome","outcome":outcome(&s.dispatch(id,envelope,access)?)}))},
    }
}
/// A single bounded frame; protocol failures are returned without mutating the session.
pub fn handle(s:&mut Session,line:&str,access:Access)->Value{handle_with_storage(s,line,access,None)}
pub fn handle_with_storage(s:&mut Session,line:&str,access:Access,storage:Option<&mut Storage>)->Value{
    let parsed=serde_json::from_str::<Frame>(line);let id=parsed.as_ref().map(|f|f.request_id.clone()).unwrap_or_default();
    let result=match parsed{Ok(f) if f.protocol==PROTOCOL=>run(s,f,access,storage).map_err(error),Ok(_)=>Err(json!({"code":"protocol_mismatch","message":"Expected protocol 1"})),Err(_)=>Err(json!({"code":"invalid_frame","message":"Invalid JSON or request shape"}))};
    let session=format!("{:032x}",s.id());let revision=s.revision().to_string();match result{Ok(result)=>json!({"protocol":PROTOCOL,"request_id":id,"session":session,"revision":revision,"ok":true,"result":result}),Err(error)=>json!({"protocol":PROTOCOL,"request_id":id,"session":session,"revision":revision,"ok":false,"error":error})}
}

/// Public TypeScript schema for the experimental DTOs; kept alongside Rust wire types.
/// Generated by extraction, not automatic reflection of serde.
pub const TYPESCRIPT_SCHEMA:&str=r###"// Generated by scripts/generate-contracts.mjs from flush-engine/src/wire.rs.
// Experimental protocol 1. IDs and revisions are strings, never JS numbers.
export const PROTOCOL = 1 as const;
export type Id = string;
export type Revision = string;
export type Rational = {numerator:string;denominator:string};
export type Settings = {width:number;height:number;fps:Rational;duration:Rational};
export type Vec2 = {x:number;y:number};
export type Color = {r:number;g:number;b:number;a:number};
export type GradientSpec = {kind:'Linear'|'Radial';start:Vec2;end:Vec2;colors:[Color,Color];spread:'Pad'|'Repeat'|'Reflect'};
export type Paint = 'None' | {Solid:Color} | {Gradient:GradientSpec};
export type BlendMode = 'Normal'|'Multiply'|'Screen'|'Add';
export type WidthSample = {t:number;width:number};
export type Stroke = {paint:Paint;width:number;cap:'Butt'|'Round'|'Square';join:'Miter'|'Round'|'Bevel'};
export type Transform = {position:Vec2;depth:number;pivot:Vec2;rotation:number;scale:Vec2;skew:Vec2};
export type Appearance = {fill:Paint;stroke:Stroke;opacity:number;blend_mode:BlendMode;visible:boolean};
export type Target = {root:Id;entity:Id;instance_path:Id[]};
export type Time = {numerator:number;denominator:number}; // reduced, nonnegative, <= 10^12
export type Channel = 'Position'|'Opacity';
export type AnimatedValue = {Position:Vec2}|{Opacity:number};
export type Interpolation = 'Linear'|'Step';
export type Keyframe = {id:Id;time:Time;value:AnimatedValue;interpolation:Interpolation};
export type Track = {id:Id;entity:Id;channel:Channel;keys:Keyframe[]};
export type Command =
 | {id:'TIM-013';composition:Id;action:{kind:'create';entity:Id;channel:Channel}|{kind:'remove';track:Id}}
 | {id:'ANI-001';composition:Id;track:Id;time:Time;value:AnimatedValue}
 | {id:'ANI-002';composition:Id;track:Id;key:Id}
 | {id:'ANI-003';composition:Id;track:Id;key:Id;time:Time}
 | {id:'ANI-004';composition:Id;track:Id;key:Id;value:AnimatedValue}
 | {id:'ANI-007';composition:Id;track:Id;key:Id;interpolation:Interpolation}
 | {id:'HIE-002';targets:Target[];name:string}
 | {id:'HIE-003';targets:Target[]}
 | {id:'TRF-011';targets:Target[];parent:Target|null;preserveWorld:true}
 | {id:'VEC-004';composition:Id;entity:Id;segment:Id;t:number}
 | {id:'VEC-006';composition:Id;entity:Id;vertex:Id;position:Vec2}
 | {id:'VEC-007';composition:Id;entity:Id;vertex:Id;outgoing:boolean;position:Vec2;smooth:boolean}
 | {id:'VEC-001';composition:Id;layer:Id;anchors:{position:Vec2;incoming:Vec2;outgoing:Vec2}[];closed:boolean;appearance:Appearance}
 | {id:'VEC-003';composition:Id;layer:Id;origin:Vec2;width:number;height:number;radii:[number,number,number,number];shape?:ShapeKind;appearance:Appearance}
 | {id:'VEC-015';composition:Id;entity:Id;center:Vec2;radius:number}
 | {id:'VEC-009';composition:Id;entity:Id;start:Vec2;end:Vec2}
 | {id:'VEC-016';composition:Id;layer:Id;point:Vec2;fill:Paint;gap_tolerance:number}
 | {id:'VEC-017';composition:Id;entity:Id}
 | {id:'DOC-008';composition:Id;width:number;height:number;fps_n:string;fps_d:string;frames:string}
 | {id:'DOC-009'|'EDT-001'|'EDT-002'}
 | {id:'EDT-010';entry_id:Revision}
 | {id:'TRF-002';targets:Target[];angle:number;pivot:Vec2;space:'scene'|'parent'|'local'}
 | {id:'TRF-003';targets:Target[];factors:Vec2;pivot:Vec2;space:'scene'|'parent'|'local'}
 | {id:'TRF-004';targets:Target[];angles:Vec2;pivot:Vec2;space:'scene'|'parent'|'local'}
 | {id:'TRF-005';targets:Target[];pivot:Vec2;space:'scene'|'local';preserveAppearance:boolean}
 | {id:'TRF-001';targets:Target[];delta:Vec2;space:'scene'|'parent'|'local'}
 | {id:'APP-001';targets:Target[];fill:Paint}
 | {id:'APP-004';target:Target;channel:'fill'|'stroke';gradient:GradientSpec}
 | {id:'APP-003';target:Target;profile:WidthSample[]}
 | {id:'APP-002';targets:Target[];stroke:Stroke}
 | {id:'APP-005';targets:Target[];opacity:number}
 | {id:'APP-006';targets:Target[];mode:BlendMode};
export type Query = {kind:'tracks';composition:Id;offset:number;limit:number} | {kind:'geometry_at';composition:Id;time:Time} | {kind:'geometry';composition:Id} | {kind:'summary'|'history'} | {kind:'layers'|'entities';composition:Id;offset:number;limit:number} | {kind:'inspector';composition:Id;entity:Id};
export type Operation = {op:'save';expected_revision:Revision} | {op:'hello'} | {op:'query';query:Query} | {op:'events';after:Revision} | {op:'dispatch';project:Id;expected_revision:Revision;command:Command};
export type Request = {protocol:1;request_id:Id;session:Id|null;body:Operation};
export type SceneRow = {id:Id;name:string;settings:Settings};
export type LayerRow = {id:Id;name:string;kind:'Group'|'Drawing'|'Audio'|'Camera';parent:Id|null;visible:boolean;locked:boolean;solo:boolean;sibling_index:number};
export type EntityRow = {id:Id;name:string;kind:'Object'|'Group';layer:Id;parent:Id|null;visible:boolean;locked:boolean;sibling_index:number};
export type HistoryRow = {id:Revision;label:string;commands:string[];patch_count:number};
export type PathTopology = {id:Id;winding:"NonZero"|"EvenOdd";contours:{closed:boolean;vertices:{id:Id;position:Vec2}[];segments:{id:Id;from:Id;to:Id;control1:Vec2;control2:Vec2}[]}[]};
export type ShapeKind = {kind:'ellipse'}|{kind:'arc';start:number;sweep:number}|{kind:'polygon';sides:number;inner_ratio:number;corner_radius:number};
export type ParametricShape = {width:number;height:number;shape:ShapeKind};
export type GeometryRow = {width_profile?:WidthSample[];width_outline?:string|null;primitive?:ParametricShape|null;topology?:PathTopology|null;kind?:'rectangle'|'path';fill_rule?:'nonzero'|'evenodd';bounds_origin?:Vec2;id:Id;name:string;layer:Id;locked:boolean;width:number;height:number;radii:[number,number,number,number];position:Vec2;pivot:Vec2;path:string;matrix:[number,number,number,number,number,number];appearance:Appearance};
export type ProjectionData = {kind:'tracks';total:number;rows:Track[]} | {kind:'geometry';rows:GeometryRow[]} | {kind:'summary';name:string;scenes:SceneRow[]} | {kind:'layers';total:number;rows:LayerRow[]} | {kind:'entities';total:number;rows:EntityRow[]} | {kind:'inspector';row:EntityRow;transform:Transform;appearance:Appearance|null} | {kind:'history';cursor:number;rows:HistoryRow[]};
export type Projection = {project:Id;revision:Revision;data:ProjectionData};
export type Outcome = {command_id:string;revision:Revision;kind:'Committed'|'NoChange'|'Validated'|'HistoryMoved';history_cursor:number;changes:{compositions:Id[];entities:[Id,Id][];invalidations:('Composition'|'WorldBounds'|'Material'|'GeometryMaterial')[]}};
export type Result = {kind:'saved';revision:Revision} | {kind:'hello';project:Id;revision:Revision;persistent?:boolean} | {kind:'projection';projection:Projection} | {kind:'outcome';outcome:Outcome} | {kind:'events';revision:Revision;events:Outcome[]} | {kind:'resync';revision:Revision};
export type Reply = {protocol:1;request_id:Id;session:Id;revision:Revision} & ({ok:true;result:Result}|{ok:false;error:{code:string;message:string}});
"###;
