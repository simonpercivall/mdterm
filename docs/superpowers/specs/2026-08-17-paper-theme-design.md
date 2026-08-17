# Paper theme — design

- **Date:** 2026-08-17
- **Status:** Implemented on `paper-theme`; implementation reviewed (0 major
  findings), review fixes folded in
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
necessarily upstreaming: the theme core is confined to `theme.rs` plus one
resolution change in `main.rs`; the incidental touches (help strings, README,
cache invalidation in `image.rs`) are listed under Files touched. If upstream lands
a theming system, a conflict is acceptable and we re-implement at that point.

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
| `help_hint` | `#595959` | help line hints |
| `scrollbar_track` | `#F0F0F0` | scrollbar track |
| `scrollbar_thumb` | `#A6A6A6` | scrollbar thumb |
| `h1` | `#000000` | heading 1 (black, bold carries the weight) |
| `h2` | `#0000EE` | heading 2 — navy |
| `h3` | `#4B0082` | heading 3 — indigo |
| `h4` | `#008000` | heading 4 — forest |
| `h5` | `#8B6508` | heading 5 — dark goldenrod |
| `h6` | `#595959` | heading 6 — quiet grey |
| `heading_separator` | `#D9D9D9` | rule under headings |
| `code_bg` | `#F6F8FA` | code block panel (light grey, GitHub convention) |
| `code_border` | `#A6A6A6` | code block border (matches tables/frame) |
| `code_label` | `#595959` | code block language label |
| `syntect_theme` | `"InspiredGitHub"` | syntax colors for code |
| `inline_code_fg` | `#B22222` | inline code — firebrick |
| `inline_code_bg` | `#F2F2F2` | inline code chip |
| `inline_code_tick` | `#A6A6A6` | backticks |
| `blockquote_bar` | `#808080` | quote bar |
| `link` | `#0000EE` | link text |
| `link_url` | `#595959` | link URL in picker |
| `bullet` | `#404040` | list bullets |
| `task_done` | `#008000` | checked task |
| `task_pending` | `#808080` | unchecked task |
| `rule` | `#C0C0C0` | horizontal rules |
| `table_border` | `#A6A6A6` | table borders |
| `table_header` | `#0000EE` | table header row |
| `search_prompt` | `#8B6508` | search prompt |
| `search_match_bg` | `#FFFF99` | non-current search hits |
| `search_current_bg` | `#FFD700` | current match |
| `search_current_fg` | `#000000` | current match text |
| `search_no_match` | `#B22222` | "no match" message |
| `overlay_bg` | `#F5F5F5` | overlay panels (TOC, pickers) |
| `overlay_border` | `#A6A6A6` | overlay border |
| `overlay_selected_bg` | `#D9D9D9` | selected overlay row |
| `overlay_selected_fg` | `#000000` | selected overlay text |
| `overlay_text` | `#000000` | overlay text |
| `overlay_muted` | `#595959` | overlay secondary text |
| `image_fg` | `#008000` | image placeholder |
| `slide_indicator` | `#8B6508` | slide position indicator |
| `math_fg` | `#B22222` | inline math |
| `line_number` | `#707070` | code line numbers (quiet folio, still 4.6:1) |
| `json_key` | `#0000EE` | JSON keys |
| `json_string` | `#008000` | JSON strings (clears the 4.5 bar by ~0.01 — recheck on any nudge) |
| `json_number` | `#8B6508` | JSON numbers |
| `json_bool` | `#4B0082` | JSON booleans |
| `json_null` | `#595959` | JSON null |
| `json_bracket` | `#404040` | JSON brackets |
| `json_path` | `#4B0082` | JSON path display |
| `json_focus_bg` | `#F0F0F0` | JSON focused card fill (subtle; border + title carry focus) |

Design language: colors that carry *meaning* (links, headings, task state) use the
five ink accents; chrome uses the neutral text greys (`#404040`, `#595959`), the
glyph greys (`#808080`), and the hairline/fill greys (`#707070` folios, `#A6A6A6`
borders, `#C0C0C0` rules, `#D9D9D9` separators/selected rows, `#F0F0F0` fills).
Pure black is reserved for body text. Two rules the palette is
audited against (legibility, not accessibility ceremony — every value below passes
on the background it actually renders on):

- Text roles (`fg`, headings, prompts, `link_url`, overlay text, JSON values, line
  numbers) hold ≥ ~4.5:1 against their real background — which includes panel
  backgrounds (`#F6F8FA`, `#F5F5F5`), the overlay selected row (`#D9D9D9`), the
  JSON focused-card fill (`#F0F0F0`), and search highlights (`#FFFF99`), not just
  white.
- Glyph roles that don't carry reading text (`blockquote_bar`, `task_pending`,
  `inline_code_tick`, hairlines) may sit lower; `#808080` stays available for
  those.

`json_bool` stays indigo alongside `json_path` (firebrick would read as an error
state for `true`); they don't share a line.

## Selection and toggle

- `Theme`'s private `is_dark: bool` becomes a `pub(crate) ThemeKind` (`Dark`,
  `Light`, `Paper`) — `pub(crate)` because `main.rs` names the type in the clap
  derive and calls `from_name`; it is the single source of theme *names* as well as
  kind: it derives clap's
  `ValueEnum` (so `-T` help text and validation come from one place) and backs a
  `from_name(&str) -> Option<ThemeKind>` used by the config path. No theme-name
  string lists in `main.rs`.
- The `t` key **cycles**: `dark → light → paper → dark`. Rationale: the existing
  dark↔light hop keeps its muscle memory, paper is adjacent to dark in *both*
  directions (the daily pair is always one press apart), and the cycle reads as a
  brightness dial — dark, grey-light, white — until it wraps. (Earlier draft had
  `dark → paper → light`; flipped on review — that order made every `t` press from
  paper land on Latte, the theme this fork exists to avoid.)
- Pressing `t` shows a toast naming the new theme ("theme: paper"), mirroring the
  `l` handler's "Line numbers ON" toast. `Theme::name()` (dead code today) becomes
  its caller.
- CLI: `-T` accepts `dark|light|paper` only, validated by clap — a typo is a parse
  error, not a silent dark fallback. The doc comment is just "Theme"; clap's
  auto-generated `[possible values: …]` does the enumerating.
- Config: `theme = "paper"` selects it. An unknown name in config warns on stderr
  and falls back to dark — and the warning fires only when the config value is
  actually used (passing `-T` silences it, since the config never reaches
  resolution). Config remains a soft boundary so existing setups never break.
  Values match exactly (lowercase), as today.
- Both `t` handler sites (normal mode, `viewer.rs:1630`; slide mode, `viewer.rs:1831`
  — normal delegates to it) call `theme.toggle()`, so changing `toggle()` to the
  cycle updates both with no viewer.rs logic edits. Help overlay text
  ("Toggle dark / light theme") updated to name the cycle.
- The `t` key is only handled in Normal mode; overlay modes swallow it (existing
  behavior — no theme switch with the TOC open). No change.

## Image pre-render invalidation

Sixel pre-renders bake transparency against the theme `bg` at render time, and the
cache was invalidated only when `content_width` changed. Today's dark↔light toggle
already carries this artifact; on paper it becomes glaring — transparent PNGs keep
dark fringes on a white page. (Half-block — the universal fallback — blends alpha
at *draw* time against the live bg, and kitty/iTerm2/Terminology never composite;
their caches carry no baked bg. Implementation review corrected an earlier draft
of this section that claimed half-block bakes at pre-render.)

Fix rides along: on a `bg` change, drop the sixel cache, clear in-flight tracking,
and replace the mpsc render channel — `poll_pre_rendered` filters stale in-flight
results by `content_width` only, and width doesn't change on a toggle, so an
in-flight render baked against the old bg would otherwise pass the filter and land
in the cache; the channel swap makes its send fail silently on the orphaned
channel. The other protocol caches survive a bg change, avoiding a needless
reload flash. Full-cache invalidation stays tied to `content_width` changes.

## Error handling

- Bad `-T` value: clap rejects it at argument parsing (exit with usage error).
- Bad config theme (only when no `-T` override): `eprintln!` warning naming the
  invalid value and the fallback, then dark. (Today this fails silently.)

## Known non-issues

- mdterm paints every cell with `bg`, so on a translucent/image-background
  terminal paper renders as an opaque white sheet — same as dark today, no
  translucency to restore.
- `markdown.rs` resolves `syntect_theme` with a fallback to `base16-ocean.dark`
  (a *dark* theme) on unknown names. `"InspiredGitHub"` is verified present in
  syntect 5.3's bundled set, but a future typo would put dark syntax colors on
  paper's pale code panel — silently. Left as-is (pre-existing behavior), noted
  here so the trap is known.
- InspiredGitHub's weakest colors (comments `#969896`, tags) sit ~2.7–2.9:1 on the
  code panel — identical to what `light` ships today; inherent to the syntect
  theme, not to paper.

## Testing

Unit tests in `theme.rs`:

1. `paper()` constructs with `ThemeKind::Paper` (light family).
2. `toggle()` cycles `dark → light → paper → dark` from each starting theme.
3. Distinctness guard, scoped precisely: walk a named list of `paper()`'s text and
   glyph fields (`fg`, `title`, `position`, `help_hint`, `h1`–`h6`,
   `inline_code_fg`, `link`, `link_url`, `bullet`, `task_done`, `task_pending`,
   `search_prompt`, `search_current_fg`, `search_no_match`, `overlay_selected_fg`,
   `overlay_text`, `overlay_muted`, `image_fg`, `slide_indicator`, `math_fg`,
   `line_number`, `code_label`, `json_key`, `json_string`, `json_number`,
   `json_bool`, `json_null`, `json_bracket`, `json_path`, `table_header`) and
   assert each differs from `bg`, `code_bg`, `overlay_bg`, `overlay_selected_bg`,
   `inline_code_bg`, and `json_focus_bg` (catches copy-paste whites, including the
   near-white fills; this is a distinctness check, not the contrast rule above —
   glyph fields are included deliberately). Explicit list — not all fields:
   `light`'s `code_bg` legitimately equals its `bg`, so a blanket field-walk would
   fail on existing themes if ever pointed at them.

No snapshot or rendering tests — the palette was accepted visually; its values are
fixed data, not logic.

## Files touched

- `src/theme.rs` — `ThemeKind`, `paper()`, `toggle()` cycle, `name()`, `from_name`
- `src/main.rs` — theme resolution via `ThemeKind` (clap `ValueEnum`), warning on
  bad config value when used
- `src/config.rs` — unchanged (no schema change; the warning lives at resolution
  in `main.rs`)
- `src/viewer.rs` — help overlay string ("Toggle dark / light theme" → cycle),
  theme toast on `t`
- `src/image.rs` — invalidate pre-render caches on `bg` change
- `README.md` — five spots reference "dark or light" (features list, `--theme`
  example, keybinding table, config sample, CLI help excerpt)
- `CLAUDE.md` — "Two complete themes" → three (stale docs mislead future agents)

Everything else (HTML export, JSON view, piped output) reads the theme through
existing fields and needs no changes; image rendering needs only the cache
invalidation above.
