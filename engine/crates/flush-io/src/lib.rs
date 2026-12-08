//! V01 stored-ZIP persistence. No extraction, network or automatic migration.
#![forbid(unsafe_code)]
pub mod archive;
pub mod manifest;
pub mod migration;
pub mod recovery;
use std::{fmt,io};
#[derive(Debug)]
pub enum Error { Io(io::Error), Zip(zip::result::ZipError), Json(serde_json::Error), Document(flush_document::DocumentError), Invalid(&'static str), UnsupportedVersion, Conflict }
impl fmt::Display for Error { fn fmt(&self,f:&mut fmt::Formatter<'_>)->fmt::Result { write!(f,"persistence: {self:?}") } }
impl std::error::Error for Error {}
impl From<io::Error> for Error {fn from(e:io::Error)->Self{Self::Io(e)}}
impl From<zip::result::ZipError> for Error {fn from(e:zip::result::ZipError)->Self{Self::Zip(e)}}
impl From<serde_json::Error> for Error {fn from(e:serde_json::Error)->Self{Self::Json(e)}}
impl From<flush_document::DocumentError> for Error {fn from(e:flush_document::DocumentError)->Self{Self::Document(e)}}
pub type Result<T> = std::result::Result<T,Error>;

pub mod svg;
