//! What the fork's menu shows beyond upstream's. Only macOS draws it.

use std::path::PathBuf;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TrayExtra {
    pub note: Option<String>,
    pub badge: Option<TrayBadge>,
    pub is_hidden: bool,
    pub stays_open: bool,
    /// A row, or with a label the header, of what `TrayClient`s fill.
    pub is_client: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TrayClient {
    pub source: TraySource,
    pub speed: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum TraySource {
    /// An app's bundle, or the program of a process that has none.
    App(PathBuf),
    Process(String),
    Device(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TrayBadge {
    pub text: String,
    pub tone: TrayTone,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TrayTone {
    Blue,
    Gray,
    Green,
    Orange,
    Red,
}
