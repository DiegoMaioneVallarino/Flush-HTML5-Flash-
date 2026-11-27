//! cargo run -p flush-render --example headless -- <fixture.json> <output.png> [count] [frame] [static|animated]
use flush_render::{LabScene,write_png};
use std::{env,fs,io,path::Path};
fn run()->Result<(),Box<dyn std::error::Error>> {
    let args:Vec<String>=env::args().skip(1).collect();
    if !(2..=5).contains(&args.len()) { return Err("usage: headless <fixture.json> <output.png> [count] [frame] [static|animated]".into()); }
    let fixture=fs::read_to_string(&args[0])?;
    let s=LabScene::from_json(&fixture)?;
    let count=args.get(2).map(|v|v.parse::<u32>()).transpose()?.unwrap_or(s.default_count);
    let frame=args.get(3).map(|v|v.parse::<u32>()).transpose()?.unwrap_or(0);
    let animated=match args.get(4).map(String::as_str).unwrap_or("static") {"static"=>false,"animated"=>true,_=>return Err("invalid mode".into())};
    let plan=s.plan(count,frame,animated)?;
    let mut png=Vec::new(); write_png(&plan,&mut png)?;
    let output=Path::new(&args[1]);
    if let Some(parent)=output.parent().filter(|p|!p.as_os_str().is_empty()) {fs::create_dir_all(parent)?;}
    // Do not overwrite the reviewed reference or any existing output implicitly.
    let file=fs::OpenOptions::new().write(true).create_new(true).open(output)?;
    use io::Write; let mut writer=io::BufWriter::new(file); writer.write_all(&png)?;writer.flush()?;
    println!("{}x{} | {} rectangles | frame {} | {} | {}",plan.width,plan.height,count,frame,if animated{"animated"}else{"static"},output.display()); Ok(())
}
fn main(){if let Err(e)=run(){eprintln!("{e}");std::process::exit(1);}}
