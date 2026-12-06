//! Explicit checkpoint recovery to a distinct, new file. Never repair the source in place.
use crate::{archive,Error,Result};use std::path::Path;
pub fn recover(source:&Path,destination:&Path)->Result<String>{if source==destination{return Err(Error::Invalid("recovery must use another path"));}let (project,_)=archive::load(source)?;archive::save(destination,&project,None)}
