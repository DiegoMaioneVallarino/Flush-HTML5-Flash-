use crate::{Error,Result};
use flush_types::ProjectId;
use serde::{Serialize,Deserialize};
use sha2::{Sha256,Digest};
pub const VERSION:u32=1;
pub const MAX_MANIFEST:usize=64*1024;
#[derive(Debug,Serialize,Deserialize)]
#[serde(rename_all="camelCase",deny_unknown_fields)]
pub struct Manifest {
 pub schema_version:u32,pub min_reader_version:u32,pub project_id:ProjectId,
 pub engine_version:String,pub color_space:String,pub time_base:String,pub coordinate_convention:String,
 pub dependencies:Vec<String>,pub extensions:Vec<String>,pub project_bytes:u64,pub project_sha256:String,
}
pub fn digest(bytes:&[u8])->String{format!("{:x}",Sha256::digest(bytes))}
impl Manifest {
 pub fn new(id:ProjectId,bytes:&[u8])->Self{Self{schema_version:VERSION,min_reader_version:VERSION,project_id:id,engine_version:env!("CARGO_PKG_VERSION").into(),color_space:"sRGB".into(),time_base:"rational".into(),coordinate_convention:"x-right-y-down".into(),dependencies:vec![],extensions:vec![],project_bytes:bytes.len() as u64,project_sha256:digest(bytes)}}
 pub fn validate(&self,bytes:&[u8])->Result<()> {
  crate::migration::check(self.schema_version,self.min_reader_version)?;
  if self.color_space!="sRGB"||self.time_base!="rational"||self.coordinate_convention!="x-right-y-down"||!self.dependencies.is_empty()||!self.extensions.is_empty(){return Err(Error::Invalid("unsupported manifest capabilities"));}
  if self.project_bytes!=bytes.len() as u64||self.project_sha256!=digest(bytes){return Err(Error::Invalid("project integrity mismatch"));} Ok(())
 }
}
