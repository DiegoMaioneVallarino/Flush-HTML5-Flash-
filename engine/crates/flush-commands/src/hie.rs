use crate::{CommandError,transaction::{Patch,targets}};
use flush_document::{Project,hierarchy};
use flush_types::EntityAddress;
/// Structural patches retain only changed entity/layer records; allocator never rewinds.
pub(crate) fn apply(p:&mut Project,patches:&mut Vec<Patch>,addresses:&[EntityAddress],operation:super::transaction::HierarchyEdit<'_>)->Result<(),CommandError>{
 if patches.iter().any(|x|matches!(x,Patch::Hierarchy{..})){return Err(CommandError::BudgetExceeded)}let items=targets(p,addresses)?;let comp=items[0].0;let before=p.composition(comp)?.clone();let ids:Vec<_>=items.iter().map(|x|x.1).collect();
 use super::transaction::HierarchyEdit as H;
 match operation{H::Group(name)=>{hierarchy::group(p,comp,&ids,name.into())?;},H::Ungroup=>{if ids.len()!=1{return Err(CommandError::InvalidPayload)}hierarchy::ungroup(p,comp,ids[0])?;},H::Reparent(parent)=>{if ids.len()!=1{return Err(CommandError::InvalidPayload)}let parent=match parent{Some(a)=>{if a.root!=comp||!a.instance_path.is_empty(){return Err(CommandError::InvalidPayload)}Some(a.entity)},None=>None};hierarchy::reparent(p,comp,ids[0],parent)?;}}
 let after=p.composition(comp)?;let entity_keys:std::collections::BTreeSet<_>=before.entities.keys().chain(after.entities.keys()).copied().collect();let layer_keys:std::collections::BTreeSet<_>=before.layers.keys().chain(after.layers.keys()).copied().collect();
 let entities:Vec<_>=entity_keys.into_iter().filter_map(|id|{let a=before.entities.get(&id);let b=after.entities.get(&id);(a!=b).then(||(id,a.cloned(),b.cloned()))}).collect();let layers:Vec<_>=layer_keys.into_iter().filter_map(|id|{let a=before.layers.get(&id);let b=after.layers.get(&id);(a!=b).then(||(id,a.cloned(),b.cloned()))}).collect();
 if entities.is_empty()&&layers.is_empty(){return Ok(())}if entities.len()+layers.len()>256||patches.len()>=super::transaction::MAX_PATCHES{return Err(CommandError::BudgetExceeded)}
 // Bound retained record sizes: V02 patch budget excludes large extension blobs and very large sibling arrays.
 let mut cost=0usize;for (_,a,b) in &entities{for e in a.iter().chain(b.iter()){cost=cost.saturating_add(512+e.name.len()+16*(e.ordered_children.len()+e.components.asset_refs.len()));for v in e.components.extensions.values(){cost=cost.saturating_add(v.bytes.len()+256);}}}for (_,a,b) in &layers{for l in a.iter().chain(b.iter()){cost=cost.saturating_add(256+l.name.len()+16*(l.ordered_root_entities.len()+l.ordered_child_layers.len()));}}if cost>1024*1024{return Err(CommandError::BudgetExceeded)}
 patches.push(Patch::Hierarchy{composition:comp,entities,layers});Ok(())
}
