# ascii-royale (Asciiverse packaging)

Chad Fowler's battle royale (Rust, Ratatui, iroh, rodio, MIT), packaged for
the Asciiverse catalog (id `ascii-royale`, kind `game`, genre `action`). Not
our code: keep our changes small and separate, and list every one in
PATCHES.md. Upstream's design is in `DESIGN.md`.

- `upstream` is github.com/chad/ascii-royale (branch `main`, no tags); ours is
  branch `asciiverse`, `origin` github.com/theasciiverse/ascii-royale.
- Build: `cargo build --release --locked` (needs `libasound2-dev`; the last
  crate alone takes minutes); test: `cargo test --locked`.
- Release: tag `v<version>+<date of upstream's last commit>-av.<n>`, push it.
- State is in `$XDG_STATE_HOME/ascii-royale`. Scripted runs set a scratch
  `HOME` and `XDG_STATE_HOME` in the same command.
- Preview: `asciiverse/record-preview.sh target/release/ascii-royale`.
- Catalog drafts: `asciiverse/ascii-royale.toml` and `.md`, copied to hub.
