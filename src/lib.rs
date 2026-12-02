#![deny(missing_docs)]

//! Framework-agnostic RSS 2.0, Atom 1.0, and JSON Feed 1.1 generator.
//!
//! `rumenx-feed` checks URLs when a field is set. It does not open a network
//! connection and it does not depend on a web framework.

mod atom;
mod error;
mod escape;
mod json;
mod model;
mod rss;

pub use chrono::{DateTime, Utc};
pub use error::Error;
pub use model::{
    ATOM_MIME, Author, Enclosure, Feed, Hub, Image, Item, JSON_FEED_MIME, JSON_FEED_VERSION,
    RSS_MIME, Source,
};

#[cfg(test)]
mod tests;
