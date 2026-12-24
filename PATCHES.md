# Changes from upstream

This is the Asciiverse packaging of
[ascii-royale](https://github.com/chad/ascii-royale) by Chad Fowler, a battle
royale in the terminal, in Rust (MIT, `LICENSE`). Upstream is the `upstream`
remote and has no tags; this build is `main` at ac7d977 (June 19, 2026). The
`asciiverse` branch carries the changes below, so that updates merge easily.

## The game

Rules, weapons, maps, bots and the network protocol are upstream's.

## Code

- **Start screen** (`src/ui/menu.rs`, `src/main.rs`): without a command the
  game opens a menu: play here against 1 to 15 bots, host, join with a ticket,
  the public arena, your name. After a match it comes back. Waiting for a
  connection can be given up with `q` and ends by itself after 30 seconds.
  Upstream's commands (`solo`, `host`, `join`, `play`, `browse`, `serve`) work
  as before. A match against bots opens no network connection.
- **State folder** (`src/paths.rs`, `src/ui/keys.rs`, `src/ui/profile.rs`):
  name, color and keys are in `$XDG_STATE_HOME/ascii-royale` (default
  `~/.local/state/ascii-royale`; Windows `%LOCALAPPDATA%\ascii-royale`), not
  in `~/.config`. Old files are moved across once.
- **Default name** is "player", not the login name: strangers see it in the
  arena.
- **Session logging** (`src/main.rs`, `src/ui/tui.rs`): off unless `LOG_LEVEL`
  is set, then to stderr. `LOG_LEVEL=info ascii-royale 2>royale.log` has the
  feed and the results; `debug` adds every key.

## Packaging

- `.github/workflows/asciiverse-release.yml` (new): av archives for Linux,
  macOS and Windows on x86-64 and ARM64, plus SHA256SUMS, on a `*-av.*` tag.
  Linux needs `libasound2`.
- `.github/workflows/asciiverse-smoke.yml`, `asciiverse/smoke-local.py` (new):
  hub's smoke test against this repo's own release, for the time before the
  title is in the public catalog.
- `asciiverse/record-preview.sh`, `asciiverse/drive.py` (new): the catalog
  preview.
- `asciiverse/ascii-royale.toml`, `.md`, `.cast` (new): the catalog manifest,
  store page and preview.
- `CLAUDE.md`, `PATCHES.md`, `UPSTREAM.md` (new): notes.

## The public arena

`play` and the menu's "public arena" fetch a ticket from
`https://royale.boxd.sh/ticket`. On December 24, 2026 its host answered that
with a page that checks for a human in a browser (status 503), so the game
can't get in. The store page doesn't mention the arena.
