//! Export the first composition of a saved .flush file to a new folder. Zero-based inclusive range.
use std::{io,path::PathBuf};
fn main()->Result<(),Box<dyn std::error::Error>>{
 let args:Vec<_>=std::env::args_os().skip(1).collect();if args.len()!=4{return Err(io::Error::other("usage: export_png input.flush new-directory first last").into());}
 let parse=|i:usize|->Result<u64,io::Error>{args[i].to_str().ok_or_else(||io::Error::other("invalid frame"))?.parse().map_err(|_|io::Error::other("invalid frame"))};
 flush_engine::export::export_saved(&PathBuf::from(&args[0]),&PathBuf::from(&args[1]),parse(2)?,parse(3)?)?;
 println!("PNG sequence complete");Ok(())
}
