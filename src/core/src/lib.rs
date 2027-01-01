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
//! What the service of the desktop knows, [`network`] and [`bluetooth`], is
//! asked for each time and never kept. [`people`], [`computer`], [`printers`] and [`apps`]
//! read what the system itself says.
//!
//! [`pictures`] knows what the desktop can draw. [`texts`] says all of it in the language of the person.
//!
//! System Settings is the only writer of the files in `~/.config/niri/beonux`.
//! It never rewrites the person's own `config.kdl`; it only adds the three
//! lines that load its files, once.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

pub mod agents;
pub mod apps;
pub mod attributions;
pub mod battery;
pub mod bluetooth;
pub mod cards;
pub mod computer;
pub mod corners;
pub mod displays;
pub mod entries;
pub mod guard;
pub mod input;
pub mod json;
pub mod kdl;
pub mod keys;
pub mod layouts;
pub mod main_display;
pub mod more;
pub mod names;
pub mod network;
pub mod niri;
pub mod one_row;
pub mod pages;
pub mod passkeys;
pub mod people;
pub mod pictures;
pub mod places;
pub mod printers;
pub mod search;
pub mod service;
mod settings;
pub mod share;
pub mod shell;
pub mod shortcuts;
pub mod store;
pub mod texts;
pub mod tools;
pub mod troubles;
pub mod versions;
pub mod vpn;
pub mod windows;

/// The code in the README runs with the tests.
#[cfg(doctest)]
#[doc = include_str!("../../../README.md")]
struct Readme;
