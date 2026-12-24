//! Everything is a datum, and anything can be attached to a datum by attaching another datum.

// They panic when nobody reads any more, and then the work stops halfway.
#![deny(clippy::print_stdout, clippy::print_stderr)]

pub mod agents;
pub mod api;
pub mod ask;
pub mod browse;
pub mod capture;
pub mod check;
pub mod cli;
pub mod copy;
pub mod datum;
pub mod derive;
pub mod follow;
pub mod forget;
pub mod install;
pub mod memory;
pub mod service;
pub mod sqlite;
pub mod store;
pub mod teach;
