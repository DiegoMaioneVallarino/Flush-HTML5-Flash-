//! Disposable fixture host. No access to user projects or filesystem commands.
use std::io::{self,BufRead,Write};
use flush_engine::{Session,wire};
use flush_document::{Project,SceneSettings,PositiveRational,ComponentMap,Appearance,EntityKind};
use flush_commands::{Access,Context};
use flush_types::ProjectId;
fn main()->Result<(),Box<dyn std::error::Error>>{
    let settings=SceneSettings::from_frames(960,540,PositiveRational::new(24,1)?,120)?;
    let mut p=Project::new(ProjectId::from_u128(99)?,"Bridge fixture (not editor document)".into(),settings)?;
    let c=p.scene_order()[0];let l=p.composition(c)?.layer_order[0];
    p.create_entity(c,l,"Fixture object".into(),EntityKind::Object,ComponentMap{appearance:Some(Appearance::default()),..Default::default()})?;
    let id=std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)?.as_nanos() ^ u128::from(std::process::id());
    let mut session=Session::new(id.max(1),p).map_err(|e|io::Error::other(format!("{e:?}")))?;
    let readonly=std::env::args().any(|a|a=="--read-only");
    let stdin=io::stdin();let mut input=stdin.lock();let stdout=io::stdout();let mut out=stdout.lock();
    // Cap allocations: consume input until newline without an unbounded read_line.
    const LIMIT:usize=256*1024;
    loop {let mut bytes=Vec::new();loop{let buf=input.fill_buf()?;if buf.is_empty(){return Ok(());}let n=buf.iter().position(|b|*b==b'\n').map_or(buf.len(),|i|i+1);if bytes.len()+n>LIMIT{return Err(io::Error::other("frame limit").into());}bytes.extend_from_slice(&buf[..n]);let done=buf[n-1]==b'\n';input.consume(n);if done{break;}}
        let line=std::str::from_utf8(&bytes)?;
        // This disposable fixture host grants context based on its own command routing;
        // no permission flags are accepted from wire input. Production focus is not yet wired.
        let shape:serde_json::Value=serde_json::from_str(line).unwrap_or_default();
        let command=shape["body"]["command"]["id"].as_str().unwrap_or("");
        let context=if command.starts_with("VEC-")||command.starts_with("APP-")||command.starts_with("TRF-"){Context::Object}else{Context::Project};
        let answer=wire::handle(&mut session,line,Access{read_document:true,edit_document:!readonly,context});
        serde_json::to_writer(&mut out,&answer)?;out.write_all(b"\n")?;out.flush()?;
    }
}
