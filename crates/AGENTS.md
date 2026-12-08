# Rust

- Use `thiserror` in library crates and `anyhow` only in binaries.
- Keep `fern-git` free of terminal and UI code.
- Keep the UI thread free of blocking work; git and file reads run on worker threads and report back as messages.
- Keep platform-specific code behind `#[cfg]` in one place per concern, with the same interface everywhere.
