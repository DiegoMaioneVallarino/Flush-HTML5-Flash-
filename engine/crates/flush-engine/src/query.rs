use flush_commands::Dispatcher;
use flush_document::{Appearance,EntityKind,LayerKind,SceneSettings};
use flush_math::Transform;
use flush_types::{CompositionId,EntityId,LayerId,ProjectId};
use crate::session::SessionError;
pub const MAX_PAGE:usize=256;
#[derive(Debug,Clone,PartialEq,Eq)]
pub enum Query { Geometry{composition:CompositionId}, Summary, Layers{composition:CompositionId,offset:usize,limit:usize}, Entities{composition:CompositionId,offset:usize,limit:usize}, Inspector{composition:CompositionId,entity:EntityId}, History }
#[derive(Debug,Clone,PartialEq)]
pub struct SceneRow {pub id:CompositionId,pub name:String,pub settings:SceneSettings}
#[derive(Debug,Clone,PartialEq)]
pub struct LayerRow {pub id:LayerId,pub name:String,pub kind:LayerKind,pub parent:Option<LayerId>,pub visible:bool,pub locked:bool,pub solo:bool,pub sibling_index:usize}
#[derive(Debug,Clone,PartialEq)]
pub struct EntityRow {pub id:EntityId,pub name:String,pub kind:EntityKind,pub layer:LayerId,pub parent:Option<EntityId>,pub locked:bool,pub visible:bool,pub sibling_index:usize}
#[derive(Debug,Clone,PartialEq)]
pub struct HistoryRow {pub id:u64,pub label:String,pub commands:Vec<&'static str>,pub patch_count:usize}
#[derive(Debug,Clone,PartialEq)]
pub enum Data { Geometry{rows:Vec<GeometryRow>}, Summary{name:String,scenes:Vec<SceneRow>}, Layers{total:usize,rows:Vec<LayerRow>}, Entities{total:usize,rows:Vec<EntityRow>}, Inspector{row:EntityRow,transform:Transform,appearance:Option<Appearance>}, History{cursor:usize,rows:Vec<HistoryRow>} }
#[derive(Debug,Clone,PartialEq)]
pub struct GeometryRow {pub id:EntityId,pub name:String,pub layer:LayerId,pub locked:bool,pub width:f64,pub height:f64,pub radii:[f64;4],pub position:flush_types::Vec2,pub pivot:flush_types::Vec2,pub path:String,pub matrix:[f64;6],pub appearance:Appearance}
#[derive(Debug,Clone,PartialEq)]
pub struct Projection {pub project:ProjectId,pub revision:u64,pub data:Data}
fn checked(offset:usize,limit:usize,total:usize)->Result<(),SessionError>{if limit==0||limit>MAX_PAGE||offset>total{Err(SessionError::InvalidQuery)}else{Ok(())}}
fn doc(e:flush_document::DocumentError)->SessionError{flush_commands::CommandError::Document(e).into()}
fn entity_row(c:&flush_document::Composition,e:&flush_document::Entity)->EntityRow{
    let siblings=match e.parent_id{Some(p)=>&c.entities[&p].ordered_children,None=>&c.layers[&e.layer_id].ordered_root_entities};
    let mut visible=true;let mut locked=false;let mut cur=Some(e.id);while let Some(id)=cur{let a=&c.entities[&id];visible&=a.components.appearance.map_or(true,|v|v.visible);locked|=a.locked;cur=a.parent_id;}let mut cur=Some(e.layer_id);while let Some(id)=cur{let l=&c.layers[&id];visible&=l.visible;locked|=l.locked;cur=l.parent_layer;}
    EntityRow{id:e.id,name:e.name.clone(),kind:e.kind,layer:e.layer_id,parent:e.parent_id,locked,visible,sibling_index:siblings.iter().position(|i|*i==e.id).unwrap_or(0)}
}
pub(crate) fn project(d:&Dispatcher,q:Query)->Result<Projection,SessionError>{
    let p=d.project();let data=match q {
        Query::Geometry{composition}=>{let c=p.composition(composition).map_err(doc)?;let mut rows=vec![];let solo=c.layers.values().any(|l|l.solo);let mut ls:Vec<_>=c.layer_order.iter().rev().map(|id|(*id,false,false)).collect();while let Some((lid,ancestor_locked,ancestor_solo))=ls.pop(){let l=&c.layers[&lid];if !l.visible{continue;}let active=ancestor_solo||l.solo;let locked=ancestor_locked||l.locked;ls.extend(l.ordered_child_layers.iter().rev().map(|id|(*id,locked,active)));if solo&&!active{continue;}let mut es:Vec<_>=l.ordered_root_entities.iter().rev().map(|id|(*id,locked,flush_math::Affine2::IDENTITY)).collect();while let Some((eid,parent_locked,parent_world))=es.pop(){let e=&c.entities[&eid];if e.components.appearance.is_some_and(|a|!a.visible){continue;}let locked=parent_locked||e.locked;let world=parent_world.compose(e.components.transform.matrix().map_err(|_|SessionError::InvalidQuery)?).map_err(|_|SessionError::InvalidQuery)?;es.extend(e.ordered_children.iter().rev().map(|id|(*id,locked,world)));if let (Some(r),Some(a))=(e.components.rectangle,e.components.appearance){if rows.len()>=2048{return Err(SessionError::InvalidQuery);}rows.push(GeometryRow{id:eid,name:e.name.clone(),layer:lid,locked,width:r.width,height:r.height,radii:r.effective_radii().ok_or(SessionError::InvalidQuery)?,position:e.components.transform.position,pivot:e.components.transform.pivot,path:r.svg_path().ok_or(SessionError::InvalidQuery)?,matrix:world.coefficients(),appearance:a});}}}Data::Geometry{rows}},
        Query::Summary=>Data::Summary{name:p.name().into(),scenes:p.scene_order().iter().map(|id|{let c=p.composition(*id).map_err(doc)?;Ok(SceneRow{id:*id,name:c.name.clone(),settings:c.settings})}).collect::<Result<Vec<_>,SessionError>>()?},
        Query::Layers{composition,offset,limit}=>{let c=p.composition(composition).map_err(doc)?;let total=c.layers.len();checked(offset,limit,total)?;Data::Layers{total,rows:c.layers.values().skip(offset).take(limit).map(|l|{let siblings=match l.parent_layer{Some(id)=>&c.layers[&id].ordered_child_layers,None=>&c.layer_order};LayerRow{id:l.id,name:l.name.clone(),kind:l.kind,parent:l.parent_layer,visible:l.visible,locked:l.locked,solo:l.solo,sibling_index:siblings.iter().position(|i|*i==l.id).unwrap_or(0)}}).collect()}},
        Query::Entities{composition,offset,limit}=>{let c=p.composition(composition).map_err(doc)?;let total=c.entities.len();checked(offset,limit,total)?;Data::Entities{total,rows:c.entities.values().skip(offset).take(limit).map(|e|entity_row(c,e)).collect()}},
        Query::Inspector{composition,entity}=>{let c=p.composition(composition).map_err(doc)?;let e=p.entity(composition,entity).map_err(doc)?;Data::Inspector{row:entity_row(c,e),transform:e.components.transform,appearance:e.components.appearance}},
        Query::History=>Data::History{cursor:d.history_cursor(),rows:d.history().iter().map(|e|HistoryRow{id:e.id,label:e.label.clone(),commands:e.command_ids.clone(),patch_count:e.patch_count}).collect()},
    };Ok(Projection{project:p.id(),revision:d.revision(),data})
}
#[cfg(test)]mod tests{use super::*;use flush_document::{Project,PositiveRational,ComponentMap};use flush_commands::{Access,Context};use crate::Session;
#[test]fn projections_and_pages(){let mut p=Project::new(ProjectId::from_u128(99).unwrap(),"Test".into(),SceneSettings::from_frames(640,480,PositiveRational::new(24,1).unwrap(),24).unwrap()).unwrap();let c=p.scene_order()[0];let l=p.composition(c).unwrap().layer_order[0];let e=p.create_entity(c,l,"Object".into(),EntityKind::Object,ComponentMap::default()).unwrap();let s=Session::new(1,p).unwrap();let a=Access{read_document:true,edit_document:false,context:Context::Project};assert!(matches!(s.query(1,Query::Entities{composition:c,offset:0,limit:1},a).unwrap().data,Data::Entities{total:1,rows} if rows[0].id==e));assert_eq!(s.query(1,Query::Entities{composition:c,offset:2,limit:1},a),Err(SessionError::InvalidQuery));assert!(matches!(s.query(1,Query::Inspector{composition:c,entity:e},a).unwrap().data,Data::Inspector{row,..} if row.id==e));assert!(matches!(s.query(1,Query::Layers{composition:c,offset:0,limit:1},a).unwrap().data,Data::Layers{total:1,..}));assert!(matches!(s.query(1,Query::History,a).unwrap().data,Data::History{cursor:0,..}));}}

#[cfg(test)]mod geometry_tests {
 use super::*;use flush_commands::{Access,Context,Command,Edit,Envelope};use flush_document::{Project,PositiveRational,Appearance};use flush_types::Vec2;use flush_geometry::Rectangle;use crate::Session;
 #[test]fn geometry_projection_follows_commits_and_history(){let p=Project::new(ProjectId::from_u128(99).unwrap(),"Test".into(),SceneSettings::from_frames(640,480,PositiveRational::new(24,1).unwrap(),24).unwrap()).unwrap();let c=p.scene_order()[0];let l=p.composition(c).unwrap().layer_order[0];let mut s=Session::new(1,p).unwrap();let a=Access{read_document:true,edit_document:true,context:Context::Object};let project_id=s.project_id();let command=Command::Edit(Edit::CreateRectangle{composition:c,layer:l,origin:Vec2::new(30.,40.),rectangle:Rectangle{width:100.,height:50.,radii:[5.;4]},appearance:Appearance::default()});s.dispatch(1,Envelope{request_id:1,project_id,expected_revision:0,command},a).unwrap();let q=Query::Geometry{composition:c};let first=s.query(1,q.clone(),a).unwrap();assert!(matches!(&first.data,Data::Geometry{rows} if rows.len()==1&&rows[0].matrix[4]==30.&&rows[0].path.ends_with('Z')&&rows[0].position==Vec2::new(30.,40.)&&rows[0].width==100.&&rows[0].height==50.&&rows[0].radii==[5.;4]&&rows[0].layer==l&&!rows[0].locked));s.dispatch(1,Envelope{request_id:2,project_id,expected_revision:1,command:Command::Undo},a).unwrap();assert!(matches!(s.query(1,q.clone(),a).unwrap().data,Data::Geometry{rows} if rows.is_empty()));s.dispatch(1,Envelope{request_id:3,project_id,expected_revision:2,command:Command::Redo},a).unwrap();assert_eq!(s.query(1,q,a).unwrap().data,first.data);}
}
