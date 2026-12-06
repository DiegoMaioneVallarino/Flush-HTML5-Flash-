//! EXP-002 host integration; immutable saved project session, no document revisions changed.
use std::{io,path::Path};
use flush_commands::{Access,Context};
use crate::{Session,Query,Data};
fn error(e:impl std::fmt::Debug)->io::Error{io::Error::other(format!("{e:?}"))}
pub fn export_saved(input:&Path,dir:&Path,first:u64,last:u64)->io::Result<()> {
 let (project,_)=flush_io::archive::load(input).map_err(error)?;
 let id=*project.scene_order().first().ok_or_else(||error("no scene"))?;
 let settings=project.composition(id).map_err(error)?.settings;
 flush_commands::exp::sequence_range(settings,first,last).map_err(error)?;
 let session=Session::new(1,project).map_err(error)?;let revision=session.revision();
 let access=Access{read_document:true,edit_document:false,context:Context::Project};
 flush_export::write_sequence(dir,settings.width,settings.height,first,last,|frame|{
  let time=flush_animation::Time::from_frame(frame,settings.fps.numerator(),settings.fps.denominator()).map_err(error)?;
  let p=session.query(1,Query::GeometryAt{composition:id,time},access).map_err(error)?;
  if p.revision!=revision{return Err(error("revision changed"));}
  let Data::Geometry{rows}=p.data else{return Err(error("invalid projection"));};
  if rows.iter().any(|r|r.kind!="rectangle"){return Err(error("vector path export not supported yet"));}
  Ok(rows.into_iter().map(|r|flush_export::Rect{width:r.width,height:r.height,radii:r.radii,matrix:r.matrix,fill:r.appearance.fill,stroke:r.appearance.stroke.paint,stroke_width:r.appearance.stroke.width,join:r.appearance.stroke.join,opacity:r.appearance.opacity,blend:r.appearance.blend_mode}).collect())
 })
}
