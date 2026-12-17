//! Action execution scaffolding: input injection, shell, files, clipboard and
//! coordinate mapping.
//!
//! Every action is classified by [`crate::safety::gate`] before execution.

pub mod clipboard;
pub mod coords;
pub mod files;
pub mod input;
pub mod shell;

pub use coords::{CoordinateMapper, MonitorInfo, Point};
pub use input::{Button, InputSink};
