# Paper theme — design

- **Date:** 2026-08-17
- **Status:** Approved, not yet implemented
- **Branch:** `paper-theme`

## Problem

mdterm ships two built-in themes: `dark` (Catppuccin Mocha) and `light` (Catppuccin
Latte). Latte is a muted, low-contrast pastel palette — a grey-blue background with
light grey text — not a true light theme. What is missing is a *paper* theme: white
background, black text, ink-like accent colors, legibility first.

## Goal

Add a third built-in theme, `paper`: `#FFFFFF` background, `#000000` text, accents
from the classic print/web-default palette (navy, indigo, forest green, dark
goldenrod, firebrick), neutral greys for chrome.

## Non-goals

- No pluggable/user-defined themes (TOML theme files, registries). If upstream adds
  real theming later, this change is small enough to redo.
- No changes to `dark` or `light`.
- No changes to the config file schema — `theme` stays a plain string.

## Fork rationale

This repo is a fork of `bahdotsh/mdterm`. The goal is **low conflict risk**, not
necessarily upstreaming: changes are confined to `theme.rs`, one match in `main.rs`,
and help/usage strings. If upstream lands a theming system, a conflict is acceptable
and we re-implement at that point.

## Theme data

`Theme::paper()` — every field, hex values. `syntect_theme` is a name into syntect's
bundled theme set (code-block syntax colors; mdterm paints `code_bg` itself, syntect
contributes foreground colors only).

| Field | Value | Role |
|---|---|---|
| `bg` | `#FFFFFF` | page background |
| `fg` | `#000000` | body text |
| `border` | `#A6A6A6` | frame/chrome borders |
| `title` | `#404040` | window title |
| `position` | `#595959` | position indicator |
| `help_hint` | `#808080` | help line hints |
| `scrollbar_track` | `#F0F0F0` | scrollbar track |
| `scrollbar_thumb` | `#A6A6A6` | scrollbar thumb |
| `h1` | `#000000` | heading 1 (black, bold carries the weight) |
| `h2` | `#0000EE` | heading 2 — navy |
| `h3` | `#4B0082` | heading 3 — indigo |
| `h4` | `#008000` | heading 4 — forest |
| `h5` | `#B8860B` | heading 5 — dark goldenrod |
| `h6` | `#808080` | heading 6 — quiet grey |
| `heading_separator` | `#D9D9D9` | rule under headings |
| `code_bg` | `#F6F8FA` | code block panel (light grey, GitHub convention) |
| `code_border` | `#D0D0D0` | code block border |
| `code_label` | `#808080` | code block language label |
| `syntect_theme` | `"InspiredGitHub"` | syntax colors for code |
| `inline_code_fg` | `#B22222` | inline code — firebrick |
| `inline_code_bg` | `#F2F2F2` | inline code chip |
| `inline_code_tick` | `#A6A6A6` | backticks |
| `blockquote_bar` | `#808080` | quote bar |
| `link` | `#0000EE` | link text |
| `link_url` | `#808080` | link URL in picker |
| `bullet` | `#404040` | list bullets |
| `task_done` | `#008000` | checked task |
| `task_pending` | `#808080` | unchecked task |
| `rule` | `#C0C0C0` | horizontal rules |
| `table_border` | `#A6A6A6` | table borders |
| `table_header` | `#0000EE` | table header row |
| `search_prompt` | `#B8860B` | search prompt |
| `search_match_bg` | `#FFFF99` | non-current search hits |
| `search_current_bg` | `#FFD700` | current match |
| `search_current_fg` | `#000000` | current match text |
| `search_no_match` | `#B22222` | "no match" message |
| `overlay_bg` | `#F5F5F5` | overlay panels (TOC, pickers) |
| `overlay_border` | `#A6A6A6` | overlay border |
| `overlay_selected_bg` | `#D9D9D9` | selected overlay row |
| `overlay_selected_fg` | `#000000` | selected overlay text |
| `overlay_text` | `#000000` | overlay text |
| `overlay_muted` | `#808080` | overlay secondary text |
| `image_fg` | `#008000` | image placeholder |
| `slide_indicator` | `#B8860B` | slide position indicator |
| `math_fg` | `#B22222` | inline math |
| `line_number` | `#C0C0C0` | code line numbers |
| `json_key` | `#0000EE` | JSON keys |
| `json_string` | `#008000` | JSON strings |
| `json_number` | `#B8860B` | JSON numbers |
| `json_bool` | `#4B0082` | JSON booleans |
| `json_null` | `#808080` | JSON null |
| `json_bracket` | `#404040` | JSON brackets |
| `json_path` | `#4B0082` | JSON path display |
| `json_focus_bg` | `#F0F0F0` | JSON focused row |

Design language: colors that carry *meaning* (links, headings, task state) use the
five ink accents; anything structural/chrome uses the neutral grey ramp
`#404040 → #D9D9D9`. Pure black is reserved for body text.

## Selection and toggle

- `Theme`'s private `is_dark: bool` becomes a private `kind: ThemeKind`
  (`Dark`, `Light`, `Paper`). Private field, no caller changes.
- The `t` key **cycles**: `dark → paper → light → dark`. One press from dark lands
  on paper (the daily pair); Latte stays one more press away.
- `Theme::name()` (currently dead code) returns `"paper"` for the paper kind.
- CLI: `-T` accepts `dark|light|paper` only, validated by clap — a typo is a parse
  error, not a silent dark fallback. `--help` advertises the three values.
- Config: `theme = "paper"` selects it. An unknown name in config warns on stderr
  and falls back to dark — config remains a soft boundary so existing setups never
  break. Values match exactly (lowercase), as today.
- Viewer help overlay text updated where it describes theme switching.

## Error handling

- Bad `-T` value: clap rejects it at argument parsing (exit with usage error).
- Bad config theme: `eprintln!` warning naming the invalid value and the fallback,
  then dark. (Today this fails silently.)

## Testing

Unit tests in `theme.rs`:

1. `paper()` constructs with `ThemeKind::Paper` (light family).
2. `toggle()` cycles `dark → paper → light → dark` from each starting theme.
3. Every field used as text color differs from `bg` (catches copy-paste whites).

No snapshot or rendering tests — the palette was accepted visually; its values are
fixed data, not logic.

## Files touched

- `src/theme.rs` — `ThemeKind`, `paper()`, `toggle()` cycle, `name()`
- `src/main.rs` — theme-name resolution, clap value enum
- `src/config.rs` — warning on unknown theme (load path)
- Help/usage strings (`main.rs`, `viewer.rs` help overlay)

Everything else (HTML export, JSON view, piped output, image rendering) reads the
theme through existing fields and needs no changes.
