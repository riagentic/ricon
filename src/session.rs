//! The saved session (kata app.md): an aio-rs cell. The shells are the truth
//! while ricon runs; this is what a restart restores — tabs, their folders
//! and commands, favorites, auto, and the app-wide view settings. Every
//! change is one event in `state.db` (`ax events ricon session`).
use std::path::PathBuf;

/// One saved shell: its folder and the command running in it (if any).
#[aio::data]
#[derive(Clone, Debug, PartialEq)]
pub struct ShellState {
    pub cwd: PathBuf,
    pub cmd: Option<String>,
}

/// One saved tab: its shells (parent first), which shell was active, whether
/// it was the active tab, a favorite, and its auto feature.
#[aio::data]
#[derive(Clone, Debug, PartialEq)]
pub struct TabState {
    pub shells: Vec<ShellState>,
    pub active_shell: usize,
    pub active: bool,
    pub favorite: bool,
    pub auto: bool,
}

#[aio::cell(persist, id = "session")]
pub struct Session {
    pub tabs: Vec<TabState>,
    /// Copy mode (kata ui.md): on until switched off.
    #[default(true)]
    pub copy_mode: bool,
    /// The tab list shows name rows only (`-`), not their shells (`+`).
    pub collapsed: bool,
}

#[aio::methods]
impl Session {
    /// Keep the tabs as they are now.
    pub fn keep_tabs(&mut self, tabs: Vec<TabState>) {
        self.tabs = tabs;
    }

    pub fn set_copy_mode(&mut self, on: bool) {
        self.copy_mode = on;
    }

    pub fn set_collapsed(&mut self, on: bool) {
        self.collapsed = on;
    }
}
