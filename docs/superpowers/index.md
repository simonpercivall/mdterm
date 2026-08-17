# Superpowers index

PRDs, specs, and plans for this fork, newest first.

### 2026-08-17

[x] Paper theme
: Spec: [paper-theme](./specs/2026-08-17-paper-theme-design.md)
: Third built-in theme for mdterm — white background, black text, print-classic
  accent palette (navy/indigo/forest/goldenrod/firebrick). Adds `ThemeKind` with a
  three-way `t` cycle, clap-validated `-T dark|light|paper`, and a warning on
  unknown theme names in config. Fork of `bahdotsh/mdterm`; goal is low conflict
  risk, not upstreaming.
