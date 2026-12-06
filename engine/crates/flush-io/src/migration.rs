//! Read legacy schema 1 (no animation) and schema 2; new writes require reader 2.
use crate::{Error,Result};
pub fn check(schema:u32,min_reader:u32)->Result<()> {
 if !matches!((schema,min_reader),(1,1)|(2,2)){return Err(Error::UnsupportedVersion);} Ok(())
}
