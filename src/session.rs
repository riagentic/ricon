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
/// it was the active tab, a favorite, its auto feature, and whether it shows
/// its name row only (collapsed).
#[aio::data]
#[derive(Clone, Debug, PartialEq)]
pub struct TabState {
    pub shells: Vec<ShellState>,
    pub active_shell: usize,
    pub active: bool,
    pub favorite: bool,
    pub auto: bool,
    /// New in session v2: a v1 tab reads as expanded.
    #[serde(default)]
    pub collapsed: bool,
}

/// Version 2: `collapsed` moved from the whole list onto each tab.
#[aio::cell(persist, id = "session", version = 2, migrate = up)]
pub struct Session {
    pub tabs: Vec<TabState>,
    /// Copy mode (kata ui.md): on until switched off.
    #[default(true)]
    pub copy_mode: bool,
}

/// State saved by an older version, as this one: v1 kept one `collapsed` for
/// the whole list, so every tab takes it.
pub fn up(mut old: aio::serde_json::Value, from: u32) -> Result<Session, String> {
    if from < 2
        && let Some(state) = old.as_object_mut()
        && let Some(collapsed) = state.remove("collapsed")
    {
        for tab in state.get_mut("tabs").and_then(|t| t.as_array_mut()).into_iter().flatten() {
            tab["collapsed"] = collapsed.clone();
        }
    }
    aio::serde_json::from_value(old).map_err(|e| e.to_string())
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
}
