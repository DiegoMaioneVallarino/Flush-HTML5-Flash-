use crate::{Error,Result,manifest::{Manifest,MAX_MANIFEST,digest}};
use flush_document::{Project,MAX_SNAPSHOT_BYTES};
use flush_assets::AssetOrigin;
use std::{fs::{self,File,OpenOptions},io::{Read,Write,Cursor},path::{Path,PathBuf},sync::atomic::{AtomicU64,Ordering}};
use zip::{ZipArchive,ZipWriter,CompressionMethod,write::SimpleFileOptions};
const MAX_ARCHIVE:usize=MAX_SNAPSHOT_BYTES+MAX_MANIFEST+4096;
static SERIAL:AtomicU64=AtomicU64::new(0);
fn check_assets(project:&Project)->Result<()> {
 // The registry has no byte store yet: refuse rather than silently lose embedded content.
 if project.assets().entries().values().any(|a|matches!(&a.origin,AssetOrigin::Embedded)){return Err(Error::Invalid("embedded assets require a future blob store"));} Ok(())
}
pub fn encode(project:&Project)->Result<Vec<u8>> {
 check_assets(project)?;let bytes=project.to_snapshot_json()?;let manifest=serde_json::to_vec(&Manifest::new(project.id(),&bytes))?;
 let mut writer=ZipWriter::new(Cursor::new(Vec::new()));let opts=SimpleFileOptions::default().compression_method(CompressionMethod::Stored);
 writer.start_file("manifest.json",opts)?;writer.write_all(&manifest)?;writer.start_file("project.json",opts)?;writer.write_all(&bytes)?;
 let result=writer.finish()?.into_inner();if result.len()>MAX_ARCHIVE{return Err(Error::Invalid("archive budget"));} Ok(result)
}
pub fn decode(bytes:&[u8])->Result<Project> {
 if bytes.len()>MAX_ARCHIVE{return Err(Error::Invalid("archive budget"));}
 let mut zip=ZipArchive::new(Cursor::new(bytes))?;if zip.len()!=2{return Err(Error::Invalid("expected exactly two entries"));}
 let(mut manifest,mut project)=(None,None);
 for i in 0..zip.len(){let file=zip.by_index(i)?;let (slot,limit)=match file.name(){"manifest.json"=>(&mut manifest,MAX_MANIFEST),"project.json"=>(&mut project,MAX_SNAPSHOT_BYTES),_=>return Err(Error::Invalid("unexpected archive entry"))};
  if slot.is_some()||file.compression()!=CompressionMethod::Stored||file.size()>limit as u64||file.compressed_size()!=file.size(){return Err(Error::Invalid("entry duplicate, compression or size"));}
  let size=file.size();let mut data=Vec::new();file.take(limit as u64+1).read_to_end(&mut data)?;if data.len() as u64!=size||data.len()>limit{return Err(Error::Invalid("entry length"));}*slot=Some(data);
 }
 let m:Manifest=serde_json::from_slice(&manifest.ok_or(Error::Invalid("manifest missing"))?)?;let p=project.ok_or(Error::Invalid("project missing"))?;m.validate(&p)?;
 let raw:serde_json::Value=serde_json::from_slice(&p)?;if raw.get("schema_version").and_then(|v|v.as_u64())!=Some(m.schema_version as u64){return Err(Error::Invalid("manifest/project schema mismatch"));}drop(raw);
 let result=Project::from_snapshot_json(&p)?;if result.id()!=m.project_id{return Err(Error::Invalid("project identity mismatch"));}check_assets(&result)?;Ok(result)
}
fn read(path:&Path)->Result<Vec<u8>>{let mut bytes=Vec::new();File::open(path)?.take(MAX_ARCHIVE as u64+1).read_to_end(&mut bytes)?;if bytes.len()>MAX_ARCHIVE{return Err(Error::Invalid("archive budget"));}Ok(bytes)}
pub fn load(path:&Path)->Result<(Project,String)>{let bytes=read(path)?;Ok((decode(&bytes)?,digest(&bytes)))}
fn sibling(path:&Path,suffix:&str)->Result<PathBuf>{let mut name=path.file_name().ok_or(Error::Invalid("missing file name"))?.to_os_string();name.push(suffix);Ok(path.with_file_name(name))}
pub fn backup_path(path:&Path)->Result<PathBuf>{sibling(path,".bak")}
struct Cleanup(PathBuf);impl Drop for Cleanup{fn drop(&mut self){let _=fs::remove_file(&self.0);}}
fn stage(path:&Path,bytes:&[u8])->Result<Cleanup>{let tmp=sibling(path,&format!(".tmp.{}.{}",std::process::id(),SERIAL.fetch_add(1,Ordering::Relaxed)))?;let mut file=OpenOptions::new().create_new(true).write(true).open(&tmp)?;let guard=Cleanup(tmp);file.write_all(bytes)?;file.sync_all()?;drop(file);Ok(guard)}
fn check_regular(path:&Path)->Result<bool>{match fs::symlink_metadata(path){Ok(m) if m.is_file()=>Ok(true),Ok(_)=>Err(Error::Invalid("not a regular file")),Err(e) if e.kind()==std::io::ErrorKind::NotFound=>Ok(false),Err(e)=>Err(e.into())}}
/// Single local writer. Compare the fingerprint observed at open/last save under the lock.
/// None means create-only. Existing invalid or changed files are never silently replaced.
pub fn save(path:&Path,project:&Project,expected:Option<&str>)->Result<String>{
 let lock=sibling(path,".lock")?;let lock_file=OpenOptions::new().write(true).create_new(true).open(&lock)?;let _guard=Cleanup(lock);drop(lock_file);
 let previous=if check_regular(path)?{Some(read(path)?)}else{None};
 match (&previous,expected){(None,None)=>{},(Some(b),Some(e)) if digest(b)==e=>{decode(b)?;},_=>return Err(Error::Conflict)}
 let bytes=encode(project)?;let staged=stage(path,&bytes)?;decode(&read(&staged.0)?)?;
 if let Some(old)=previous {let backup=backup_path(path)?;check_regular(&backup)?;let b=stage(&backup,&old)?;fs::rename(&b.0,&backup)?;fs::rename(&staged.0,path)?;}
 else {fs::hard_link(&staged.0,path)?;} // atomic create-only, same volume; never overwrite
 // Files are synced before rename; directory sync on Unix. Windows directory durability not certified.
 #[cfg(unix)] {let parent=path.parent().filter(|p|!p.as_os_str().is_empty()).unwrap_or(Path::new("."));File::open(parent)?.sync_all()?;}
 Ok(digest(&bytes))
}
