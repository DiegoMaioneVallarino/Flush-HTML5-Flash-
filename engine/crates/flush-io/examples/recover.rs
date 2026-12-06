use std::{path::PathBuf,io};
fn main()->Result<(),Box<dyn std::error::Error>>{let a:Vec<_>=std::env::args_os().skip(1).map(PathBuf::from).collect();if a.len()!=2{return Err(io::Error::other("Usage: recover SOURCE DESTINATION.flush").into());}flush_io::recovery::recover(&a[0],&a[1])?;println!("Recovered separate copy: {}",a[1].display());Ok(())}
