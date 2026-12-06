use flush_commands::Dispatcher;
use flush_document::{Appearance,EntityKind,LayerKind,SceneSettings};
use flush_math::Transform;
use flush_types::{CompositionId,EntityId,LayerId,ProjectId};
use crate::session::SessionError;
pub const MAX_PAGE:usize=256;
#[derive(Debug,Clone,PartialEq,Eq)]
pub enum Query { Summary, Layers{composition:CompositionId,offset:usize,limit:usize}, Entities{composition:CompositionId,offset:usize,limit:usize}, Inspector{composition:CompositionId,entity:EntityId}, History }
#[derive(Debug,Clone,PartialEq)]
pub struct SceneRow {pub id:CompositionId,pub name:String,pub settings:SceneSettings}
#[derive(Debug,Clone,PartialEq)]
pub struct LayerRow {pub id:LayerId,pub name:String,pub kind:LayerKind,pub parent:Option<LayerId>,pub visible:bool,pub locked:bool,pub solo:bool,pub sibling_index:usize}
#[derive(Debug,Clone,PartialEq)]
pub struct EntityRow {pub id:EntityId,pub name:String,pub kind:EntityKind,pub layer:LayerId,pub parent:Option<EntityId>,pub locked:bool,pub visible:bool,pub sibling_index:usize}
#[derive(Debug,Clone,PartialEq)]
pub struct HistoryRow {pub id:u64,pub label:String,pub commands:Vec<&'static str>,pub patch_count:usize}
#[derive(Debug,Clone,PartialEq)]
pub enum Data { Summary{name:String,scenes:Vec<SceneRow>}, Layers{total:usize,rows:Vec<LayerRow>}, Entities{total:usize,rows:Vec<EntityRow>}, Inspector{row:EntityRow,transform:Transform,appearance:Option<Appearance>}, History{cursor:usize,rows:Vec<HistoryRow>} }
#[derive(Debug,Clone,PartialEq)]
pub struct Projection {pub project:ProjectId,pub revision:u64,pub data:Data}
fn checked(offset:usize,limit:usize,total:usize)->Result<(),SessionError>{if limit==0||limit>MAX_PAGE||offset>total{Err(SessionError::InvalidQuery)}else{Ok(())}}
fn doc(e:flush_document::DocumentError)->SessionError{flush_commands::CommandError::Document(e).into()}
fn entity_row(c:&flush_document::Composition,e:&flush_document::Entity)->EntityRow{
    let siblings=match e.parent_id{Some(p)=>&c.entities[&p].ordered_children,None=>&c.layers[&e.layer_id].ordered_root_entities};
    EntityRow{id:e.id,name:e.name.clone(),kind:e.kind,layer:e.layer_id,parent:e.parent_id,locked:e.locked,visible:e.components.appearance.map_or(true,|a|a.visible),sibling_index:siblings.iter().position(|i|*i==e.id).unwrap_or(0)}
}
pub(crate) fn project(d:&Dispatcher,q:Query)->Result<Projection,SessionError>{
    let p=d.project();let data=match q {
        Query::Summary=>Data::Summary{name:p.name().into(),scenes:p.scene_order().iter().map(|id|{let c=p.composition(*id).map_err(doc)?;Ok(SceneRow{id:*id,name:c.name.clone(),settings:c.settings})}).collect::<Result<Vec<_>,SessionError>>()?},
        Query::Layers{composition,offset,limit}=>{let c=p.composition(composition).map_err(doc)?;let total=c.layers.len();checked(offset,limit,total)?;Data::Layers{total,rows:c.layers.values().skip(offset).take(limit).map(|l|{let siblings=match l.parent_layer{Some(id)=>&c.layers[&id].ordered_child_layers,None=>&c.layer_order};LayerRow{id:l.id,name:l.name.clone(),kind:l.kind,parent:l.parent_layer,visible:l.visible,locked:l.locked,solo:l.solo,sibling_index:siblings.iter().position(|i|*i==l.id).unwrap_or(0)}}).collect()}},
        Query::Entities{composition,offset,limit}=>{let c=p.composition(composition).map_err(doc)?;let total=c.entities.len();checked(offset,limit,total)?;Data::Entities{total,rows:c.entities.values().skip(offset).take(limit).map(|e|entity_row(c,e)).collect()}},
        Query::Inspector{composition,entity}=>{let c=p.composition(composition).map_err(doc)?;let e=p.entity(composition,entity).map_err(doc)?;Data::Inspector{row:entity_row(c,e),transform:e.components.transform,appearance:e.components.appearance}},
        Query::History=>Data::History{cursor:d.history_cursor(),rows:d.history().iter().map(|e|HistoryRow{id:e.id,label:e.label.clone(),commands:e.command_ids.clone(),patch_count:e.patch_count}).collect()},
    };Ok(Projection{project:p.id(),revision:d.revision(),data})
}
#[cfg(test)]mod tests{use super::*;use flush_document::{Project,PositiveRational,ComponentMap};use flush_commands::{Access,Context};use crate::Session;
#[test]fn projections_and_pages(){let mut p=Project::new(ProjectId::from_u128(99).unwrap(),"Test".into(),SceneSettings::from_frames(640,480,PositiveRational::new(24,1).unwrap(),24).unwrap()).unwrap();let c=p.scene_order()[0];let l=p.composition(c).unwrap().layer_order[0];let e=p.create_entity(c,l,"Object".into(),EntityKind::Object,ComponentMap::default()).unwrap();let s=Session::new(1,p).unwrap();let a=Access{read_document:true,edit_document:false,context:Context::Project};assert!(matches!(s.query(1,Query::Entities{composition:c,offset:0,limit:1},a).unwrap().data,Data::Entities{total:1,rows} if rows[0].id==e));assert_eq!(s.query(1,Query::Entities{composition:c,offset:2,limit:1},a),Err(SessionError::InvalidQuery));assert!(matches!(s.query(1,Query::Inspector{composition:c,entity:e},a).unwrap().data,Data::Inspector{row,..} if row.id==e));assert!(matches!(s.query(1,Query::Layers{composition:c,offset:0,limit:1},a).unwrap().data,Data::Layers{total:1,..}));assert!(matches!(s.query(1,Query::History,a).unwrap().data,Data::History{cursor:0,..}));}}
