//! What the fork's menu shows beyond upstream's. Only macOS draws it.

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TrayExtra {
    pub note: Option<String>,
    pub badge: Option<TrayBadge>,
    pub is_hidden: bool,
    pub stays_open: bool,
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
