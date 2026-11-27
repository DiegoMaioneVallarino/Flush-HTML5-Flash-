use crate::{Command,CommandError,history::History};
pub(crate) fn target(h:&History,c:&Command)->Result<usize,CommandError>{match c{Command::Undo=>h.undo_target(),Command::Redo=>h.redo_target(),Command::NavigateHistory{entry_id}=>h.entry_target(*entry_id),_=>Err(CommandError::Unsupported)}}
