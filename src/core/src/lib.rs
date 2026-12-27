//! What System Settings knows and decides, kept apart from its window.
//!
//! The data is small. A [`kdl::Node`] is one line of a niri file with the lines
//! inside it. [`windows::Windows`], [`input::Input`] and a list of
//! [`displays::Display`] are plain structs that are read from those nodes and
//! written back to them. Nothing is kept in memory between two changes.
//!
//! What the shell keeps is one table, [`cards::all`]. The shell is asked for
//! the values and told of a change; its file is never written from here.
//!
//! System Settings is the only writer of the files in `~/.config/niri/beonux`.
//! It never rewrites the person's own `config.kdl`; it only adds the three
//! lines that load its files, once.

pub mod cards;
pub mod displays;
pub mod guard;
pub mod input;
pub mod json;
pub mod kdl;
pub mod layouts;
pub mod niri;
pub mod pages;
pub mod search;
pub mod shell;
pub mod store;
pub mod windows;
