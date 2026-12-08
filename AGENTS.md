# Agent guidelines

- Fern has no users yet: keep no backward compatibility, and remove obsolete code and stale paths in the same change.
- Add dependencies, tools and GitHub Actions at their latest stable version; pin actions to a full commit SHA with the version in a comment.
- Add a dependency only when it clearly beats a few lines of code.
- Never launch the TUI for visual checks unless asked; the user runs it in their own terminal.
- Run `just check` before committing or pushing. Add an `#[allow]`, lint override, ignore entry or lower threshold only after the user agrees.
- cargo-deny allows BSD, ISC, Zlib and MPL-2.0 without asking; ask before GPL, LGPL, AGPL or other strong copyleft.
- Release class free. Push to main yourself once the checks pass; pushing main cuts a release (`main.yml`).
- Names are concise, one word where it reads well. Braces on every control-flow body, early returns on their own lines, blank lines between logical steps.
- No comments except directives tools need, such as lint attributes and `// SAFETY:`.
- `README.md` stays an overview plus local development instructions.
- Every change works on Windows, macOS and Linux; never assume a path separator, home folder or shell.
- Test sample data is neutral (`app`, `src/main.rs`), never the project's name or real people's names.
- Colours and theme are in `docs/design.md`; read it before UI work.
