# AGENTS.md

This file provides guidance to coding agents working with code in this repository.

## Project

mdterm is a terminal-based Markdown viewer written in Rust. It renders Markdown files with syntax highlighting, styled formatting, and interactive navigation (scrolling, keyboard/mouse controls). When stdout is not a terminal (or with `--no-color`), it prints the rendered document instead of starting the TUI: ANSI-styled by default, plain with `--no-color`.

## Build Commands

```bash
cargo build              # debug build
cargo build --release    # release build
cargo run -- <file.md>   # run with a markdown file
cargo check              # type-check without building
cargo clippy -- -D warnings  # lint (CI gate)
cargo fmt                # format code (CI runs `cargo fmt --check`)
cargo test               # run tests
cargo test -- --ignored  # HTTP image-fetch tests (each starts its own loopback server, and passes without testing anything if it can't bind)
```

## Architecture

Ten source files in `src/`:

- **main.rs** — Entry point. Uses `clap` for CLI arg parsing, handles stdin/file input, dispatches to viewer (TTY), piped output, or HTML export.
- **markdown.rs** — Stateful markdown renderer. Processes `pulldown-cmark` events into `(Vec<Line>, DocumentInfo)`. Handles syntax highlighting, math rendering (LaTeX→Unicode), image placeholders, line numbers, mermaid diagram rendering, and per-line metadata.
- **style.rs** — Data types (`Style`, `StyledSpan`, `Line`, `LineMeta`, `CodeBlockContent`, `DocumentInfo`) and word-wrapping logic (`wrap_lines`). `LineMeta` carries per-line metadata (heading, code content, list/task item with source offset, slide break, image) through wrapping. `DocumentInfo` holds code block contents for copying.
- **viewer.rs** — Interactive TUI with view modes (Normal, Search, Toc, LinkPicker, FuzzyHeading, Help). Help opens with F1, `?`, or `h` (see `is_help_toggle`). Supports slide mode, auto-reload on file changes (via notify crate), multi-file switching, interactive task checkboxes (written back to the file), the interactive JSON explorer and graph view, clipboard operations, regex search, mouse input, overlay panels, and image rendering.
- **theme.rs** — Three built-in themes (dark/light/paper) with 40+ color fields including overlay, math, image, and line number colors.
- **config.rs** — Loads `mdterm/config.toml` from `$XDG_CONFIG_HOME` if set, otherwise from the platform config dir (`dirs::config_dir()`), for persistent settings (theme, line_numbers, width). A missing or invalid file yields defaults.
- **export.rs** — HTML export with inline CSS matching the current theme.
- **image.rs** — Terminal image rendering with six protocols: Kitty (ID-based upload/placement), KittyUnicode (Kitty via Unicode placeholders, used inside tmux), iTerm2 (inline image sequences), Sixel, Terminology (file-path-based), and Unicode half-block fallback. `detect_protocol()` picks one from env vars and tmux capabilities; `MDTERM_IMAGE_PROTOCOL` forces one. Fetches images on background threads via `std::sync::mpsc` (non-blocking — `start_fetch()` spawns a thread per URL, `poll_completed()` drains results each event-loop tick) and pre-renders per-protocol output on background threads. Also handles downscaling, caching, terminal cell metric detection, and restrictions on image sources.
- **json.rs** — JSON file viewer. `render` produces a static view (semantic colors, aligned keys, tables for arrays of homogeneous objects) for piped and export output. `render_interactive` (expand/collapse cards) and `render_diagram` (graph view built on diagram.rs's `Canvas`) back the TUI, with state in `JsonViewState`.
- **diagram.rs** — Mermaid flowchart parser and ASCII art renderer. Supports node shapes (rect, rounded, diamond, circle), edge labels, topological layering, and barycenter layout optimization.

**Data flow:** markdown text → `pulldown-cmark` events → `Renderer` (markdown.rs) → `(Vec<Line>, DocumentInfo)` → `wrap_lines` (style.rs) → terminal/HTML output. JSON files (`.json`) bypass pulldown-cmark: `json::render` / `render_interactive` / `render_diagram` → `wrap_lines`.

## Key Dependencies

- **pulldown-cmark 0.11** — CommonMark parser (events/AST, math support)
- **crossterm 0.28** — Terminal control (raw mode, colors, events)
- **syntect 5** — Syntax highlighting for code blocks
- **clap 4** — CLI argument parsing
- **regex 1** — Regex search support
- **open 5** — Open URLs in browser (link picker)
- **serde + toml** — Config file parsing
- **dirs 5** — Platform config directory lookup
- **image 0.25** — Image loading and processing (PNG, JPEG, GIF, WebP, BMP, ICO, TIFF)
- **libc 0.2** — Unix FFI for terminal cell pixel metrics (ioctl TIOCGWINSZ)
- **base64 0.22** — Base64 encoding for image protocol escape sequences
- **ureq 3** — Pure-Rust HTTP client for fetching remote images (replaces shelling out to `curl`)
- **serde_json 1** — JSON parsing for the JSON file viewer
- **notify 7** — Cross-platform filesystem watcher (inotify/FSEvents/kqueue) for auto-reload
- **unicode-width 0.2** — Display width of text for wrapping and alignment

## Rust Edition

Uses Rust edition 2024 and let chains (requires rustc 1.88+).
