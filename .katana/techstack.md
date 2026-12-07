# Techstack

- Rust programming language is used
- Ratatui terminal user interface is used for rich terminal user experience
- aio-rs (core, `mode = "cli"`) holds the saved session as a persisted cell (`src/session.rs`): pure methods, one event per change, readable with `ax state ricon session` / `ax events ricon`; ricon stays a plain terminal binary (`cargo build`)
