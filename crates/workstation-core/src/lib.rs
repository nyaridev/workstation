//! Workstation's logic, without a window: scanning a workstation, `.workstation` files, Git, settings and the kit.
//! Functions take plain paths and return a value or an error text the user can read as it is.

pub mod git;
pub mod kit;
pub mod paths;
pub mod release;
pub mod scan;
pub mod settings;
pub mod start;
#[cfg(test)]
mod testing;
pub mod watch;
pub mod workstations;
