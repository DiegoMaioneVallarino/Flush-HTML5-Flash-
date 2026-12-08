//! Read legacy schemas 1–5; gradients require reader 6.
use crate::{Error,Result};
pub fn check(schema:u32,min_reader:u32)->Result<()> {
 if !matches!((schema,min_reader),(1,1)|(2,2)|(3,3)|(4,4)|(5,5)|(6,6)){return Err(Error::UnsupportedVersion);} Ok(())
}
