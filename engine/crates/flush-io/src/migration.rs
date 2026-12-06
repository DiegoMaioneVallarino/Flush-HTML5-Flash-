//! Container version gate. No earlier published container exists; never guess migrations.
use crate::{Error,Result,manifest::VERSION};
pub fn check(schema:u32,min_reader:u32)->Result<()> {
 if schema!=VERSION||min_reader==0||min_reader>VERSION||min_reader>schema{return Err(Error::UnsupportedVersion);} Ok(())
}
