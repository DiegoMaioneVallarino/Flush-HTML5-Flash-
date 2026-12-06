//! Local fixture or explicitly selected V01 project. Never accepts paths from wire.
use std::io::{self,BufRead,Write};
use flush_engine::{Session,wire};
use flush_document::{Project,SceneSettings,PositiveRational,ComponentMap,Appearance,EntityKind};
use flush_commands::{Access,Context};
use flush_types::ProjectId;
fn main()->Result<(),Box<dyn std::error::Error>>{
    let mut args=std::env::args_os().skip(1);let mut readonly=false;let mut selected=None;let mut create=false;
    while let Some(arg)=args.next(){match arg.to_str(){Some("--read-only")=>readonly=true,Some("--project")|Some("--new-project")=>{if selected.is_some(){return Err(io::Error::other("choose one project").into());}create=arg=="--new-project";selected=Some(std::path::PathBuf::from(args.next().ok_or_else(||io::Error::other("missing path"))?));},_=>return Err(io::Error::other("unknown argument").into())}}
    let settings=SceneSettings::from_frames(960,540,PositiveRational::new(24,1)?,120)?;
    let id=std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)?.as_nanos() ^ u128::from(std::process::id());
    let (p,mut storage)=if let Some(path)=selected {
        if path.extension().and_then(|x|x.to_str())!=Some("flush"){return Err(io::Error::other("expected .flush file").into());}
        if create {if readonly||path.symlink_metadata().is_ok(){return Err(io::Error::other("new file must not exist and requires write mode").into());}
            (Project::new(ProjectId::from_u128(id.max(1))?,"Loosh project".into(),settings)?,Some(wire::Storage{path,fingerprint:None}))
        }else{let (p,fingerprint)=flush_io::archive::load(&path)?;(p,Some(wire::Storage{path,fingerprint:Some(fingerprint)}))}
    }else{let mut p=Project::new(ProjectId::from_u128(99)?,"Bridge fixture (not editor document)".into(),settings)?;
        let c=p.scene_order()[0];let l=p.composition(c)?.layer_order[0];p.create_entity(c,l,"Fixture object".into(),EntityKind::Object,ComponentMap{appearance:Some(Appearance::default()),..Default::default()})?;(p,None)};
    let mut session=Session::new(id.max(1),p).map_err(|e|io::Error::other(format!("{e:?}")))?;
    let stdin=io::stdin();let mut input=stdin.lock();let stdout=io::stdout();let mut out=stdout.lock();
    // Cap allocations: consume input until newline without an unbounded read_line.
    const LIMIT:usize=256*1024;
    loop {let mut bytes=Vec::new();loop{let buf=input.fill_buf()?;if buf.is_empty(){return Ok(());}let n=buf.iter().position(|b|*b==b'\n').map_or(buf.len(),|i|i+1);if bytes.len()+n>LIMIT{return Err(io::Error::other("frame limit").into());}bytes.extend_from_slice(&buf[..n]);let done=buf[n-1]==b'\n';input.consume(n);if done{break;}}
        let line=std::str::from_utf8(&bytes)?;
        // This disposable fixture host grants context based on its own command routing;
        // no permission flags are accepted from wire input. Production focus is not yet wired.
        let shape:serde_json::Value=serde_json::from_str(line).unwrap_or_default();
        let command=shape["body"]["command"]["id"].as_str().unwrap_or("");
        let context=if command.starts_with("ANI-")||command=="TIM-013"{Context::Timeline}else if command.starts_with("HIE-")||command.starts_with("VEC-")||command.starts_with("APP-")||command.starts_with("TRF-"){Context::Object}else{Context::Project};
        let answer=wire::handle_with_storage(&mut session,line,Access{read_document:true,edit_document:!readonly,context},storage.as_mut());
        serde_json::to_writer(&mut out,&answer)?;out.write_all(b"\n")?;out.flush()?;
    }
}
