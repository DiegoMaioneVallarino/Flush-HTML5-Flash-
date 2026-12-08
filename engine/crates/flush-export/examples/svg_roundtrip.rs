//! Detached SVG round trip, not a .flush project importer or exporter.
use std::{fs::{File,OpenOptions},io::{Read,Write},path::Path};
use flush_geometry::interchange::MAX_SVG_BYTES;
fn main()->Result<(),Box<dyn std::error::Error>>{
    let args:Vec<_>=std::env::args_os().skip(1).collect();
    if args.len()!=2{return Err("usage: svg_roundtrip INPUT.svg NEW_OUTPUT.svg".into());}
    let mut input=String::new();File::open(&args[0])?.take((MAX_SVG_BYTES+1) as u64).read_to_string(&mut input)?;
    let (art,_)=flush_io::svg::import_svg(&input,1)?;
    let result=flush_export::svg::export_svg(&art)?;
    if !result.losses.is_empty(){for loss in result.losses{eprintln!("item {}: {} — {}",loss.item,loss.property,loss.reason);}return Err("losses require explicit caller approval; no output written".into());}
    let output=Path::new(&args[1]);let mut file=OpenOptions::new().write(true).create_new(true).open(output)?;
    if let Err(e)=file.write_all(result.xml.as_bytes()).and_then(|_|file.sync_all()){drop(file);let _=std::fs::remove_file(output);return Err(e.into());}
    println!("{} static items; SVG output written (IDs regenerated on import)",art.items.len());Ok(())
}
