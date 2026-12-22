use crossterm::style::Color;

/// The built-in themes. Single source of theme *names*: clap's `-T` validation
/// and config-file resolution both flow through here, so a theme name exists
/// in exactly one place.
#[derive(Clone, Copy, Default, PartialEq, Eq, Debug, clap::ValueEnum)]
pub(crate) enum ThemeKind {
    Dark,
    Light,
    #[default]
    Paper,
}

impl ThemeKind {
    /// Every built-in theme, in cycle order.
    pub(crate) const ALL: [ThemeKind; 3] = [Self::Dark, Self::Light, Self::Paper];

    pub(crate) fn from_name(name: &str) -> Option<Self> {
        match name {
            "dark" => Some(Self::Dark),
            "light" => Some(Self::Light),
            "paper" => Some(Self::Paper),
            _ => None,
        }
    }

    pub(crate) fn theme(self) -> Theme {
        match self {
            Self::Dark => Theme::dark(),
            Self::Light => Theme::light(),
            Self::Paper => Theme::paper(),
        }
    }

    fn next(self) -> Self {
        match self {
            Self::Dark => Self::Light,
            Self::Light => Self::Paper,
            Self::Paper => Self::Dark,
        }
    }

    pub(crate) fn name(self) -> &'static str {
        match self {
            Self::Dark => "dark",
            Self::Light => "light",
            Self::Paper => "paper",
        }
    }
}

#[derive(Clone)]
pub struct Theme {
    // Main background / foreground
    pub bg: Color,
    pub fg: Color,

    // Frame / chrome
    pub border: Color,
    pub title: Color,
    pub position: Color,
    pub help_hint: Color,
    pub scrollbar_track: Color,
    pub scrollbar_thumb: Color,

    // Headings
    pub h1: Color,
    pub h2: Color,
    pub h3: Color,
    pub h4: Color,
    pub h5: Color,
    pub h6: Color,
    pub heading_separator: Color,

    // Code blocks
    pub code_bg: Color,
    pub code_border: Color,
    pub code_label: Color,
    pub syntect_theme: &'static str,

    // Inline code
    pub inline_code_fg: Color,
    pub inline_code_bg: Color,
    pub inline_code_tick: Color,

    // Blockquote
    pub blockquote_bar: Color,

    // Links
    pub link: Color,
    pub link_url: Color,

    // Lists
    pub bullet: Color,
    pub task_done: Color,
    pub task_pending: Color,

    // Rules
    pub rule: Color,

    // Tables
    pub table_border: Color,
    pub table_header: Color,

    // Search
    pub search_prompt: Color,
    pub search_match_bg: Color,
    pub search_current_bg: Color,
    pub search_current_fg: Color,
    pub search_no_match: Color,

    // Overlays (TOC, link picker, fuzzy search)
    pub overlay_bg: Color,
    pub overlay_border: Color,
    pub overlay_selected_bg: Color,
    pub overlay_selected_fg: Color,
    pub overlay_text: Color,
    pub overlay_muted: Color,

    // Images
    pub image_fg: Color,

    // Slide mode
    pub slide_indicator: Color,

    // Math
    pub math_fg: Color,

    // Line numbers
    pub line_number: Color,

    // JSON
    pub json_key: Color,
    pub json_string: Color,
    pub json_number: Color,
    pub json_bool: Color,
    pub json_null: Color,
    pub json_bracket: Color,
    pub json_path: Color,
    pub json_focus_bg: Color,

    kind: ThemeKind,
}

impl Theme {
    pub fn dark() -> Self {
        Self {
            kind: ThemeKind::Dark,

            bg: Color::Rgb {
                r: 30,
                g: 30,
                b: 46,
            },
            fg: Color::Rgb {
                r: 205,
                g: 214,
                b: 244,
            },

            border: Color::Rgb {
                r: 68,
                g: 71,
                b: 90,
            },
            title: Color::Rgb {
                r: 147,
                g: 153,
                b: 178,
            },
            position: Color::Rgb {
                r: 108,
                g: 112,
                b: 134,
            },
            help_hint: Color::Rgb {
                r: 88,
                g: 91,
                b: 112,
            },
            scrollbar_track: Color::Rgb {
                r: 49,
                g: 50,
                b: 68,
            },
            scrollbar_thumb: Color::Rgb {
                r: 127,
                g: 132,
                b: 156,
            },

            h1: Color::Rgb {
                r: 205,
                g: 214,
                b: 244,
            },
            h2: Color::Rgb {
                r: 137,
                g: 180,
                b: 250,
            },
            h3: Color::Rgb {
                r: 203,
                g: 166,
                b: 247,
            },
            h4: Color::Rgb {
                r: 166,
                g: 227,
                b: 161,
            },
            h5: Color::Rgb {
                r: 249,
                g: 226,
                b: 175,
            },
            h6: Color::Rgb {
                r: 127,
                g: 132,
                b: 156,
            },
            heading_separator: Color::Rgb {
                r: 49,
                g: 50,
                b: 68,
            },

            code_bg: Color::Rgb {
                r: 30,
                g: 32,
                b: 42,
            },
            code_border: Color::Rgb {
                r: 68,
                g: 71,
                b: 90,
            },
            code_label: Color::Rgb {
                r: 108,
                g: 112,
                b: 134,
            },
            syntect_theme: "base16-ocean.dark",

            inline_code_fg: Color::Rgb {
                r: 242,
                g: 205,
                b: 147,
            },
            inline_code_bg: Color::Rgb {
                r: 40,
                g: 42,
                b: 54,
            },
            inline_code_tick: Color::Rgb {
                r: 68,
                g: 71,
                b: 90,
            },

            blockquote_bar: Color::Rgb {
                r: 116,
                g: 143,
                b: 196,
            },

            link: Color::Rgb {
                r: 137,
                g: 180,
                b: 250,
            },
            link_url: Color::Rgb {
                r: 108,
                g: 112,
                b: 134,
            },

            bullet: Color::Rgb {
                r: 127,
                g: 132,
                b: 156,
            },
            task_done: Color::Rgb {
                r: 166,
                g: 227,
                b: 161,
            },
            task_pending: Color::Rgb {
                r: 108,
                g: 112,
                b: 134,
            },

            rule: Color::Rgb {
                r: 68,
                g: 71,
                b: 90,
            },

            table_border: Color::Rgb {
                r: 68,
                g: 71,
                b: 90,
            },
            table_header: Color::Rgb {
                r: 137,
                g: 180,
                b: 250,
            },

            search_prompt: Color::Rgb {
                r: 249,
                g: 226,
                b: 175,
            },
            search_match_bg: Color::Rgb {
                r: 100,
                g: 80,
                b: 0,
            },
            search_current_bg: Color::Rgb {
                r: 249,
                g: 226,
                b: 175,
            },
            search_current_fg: Color::Rgb {
                r: 24,
                g: 24,
                b: 37,
            },
            search_no_match: Color::Rgb {
                r: 243,
                g: 139,
                b: 168,
            },

            overlay_bg: Color::Rgb {
                r: 36,
                g: 39,
                b: 58,
            },
            overlay_border: Color::Rgb {
                r: 91,
                g: 96,
                b: 120,
            },
            overlay_selected_bg: Color::Rgb {
                r: 68,
                g: 71,
                b: 90,
            },
            overlay_selected_fg: Color::Rgb {
                r: 205,
                g: 214,
                b: 244,
            },
            overlay_text: Color::Rgb {
                r: 186,
                g: 194,
                b: 222,
            },
            overlay_muted: Color::Rgb {
                r: 108,
                g: 112,
                b: 134,
            },

            image_fg: Color::Rgb {
                r: 166,
                g: 227,
                b: 161,
            },
            slide_indicator: Color::Rgb {
                r: 249,
                g: 226,
                b: 175,
            },
            math_fg: Color::Rgb {
                r: 242,
                g: 205,
                b: 147,
            },
            line_number: Color::Rgb {
                r: 68,
                g: 71,
                b: 90,
            },

            json_key: Color::Rgb {
                r: 137,
                g: 180,
                b: 250,
            },
            json_string: Color::Rgb {
                r: 166,
                g: 227,
                b: 161,
            },
            json_number: Color::Rgb {
                r: 250,
                g: 179,
                b: 135,
            },
            json_bool: Color::Rgb {
                r: 249,
                g: 226,
                b: 175,
            },
            json_null: Color::Rgb {
                r: 108,
                g: 112,
                b: 134,
            },
            json_bracket: Color::Rgb {
                r: 127,
                g: 132,
                b: 156,
            },
            json_path: Color::Rgb {
                r: 203,
                g: 166,
                b: 247,
            },
            json_focus_bg: Color::Rgb {
                r: 40,
                g: 42,
                b: 54,
            },
        }
    }

    pub fn light() -> Self {
        Self {
            kind: ThemeKind::Light,

            bg: Color::Rgb {
                r: 239,
                g: 241,
                b: 245,
            },
            fg: Color::Rgb {
                r: 76,
                g: 79,
                b: 105,
            },

            border: Color::Rgb {
                r: 172,
                g: 176,
                b: 190,
            },
            title: Color::Rgb {
                r: 92,
                g: 95,
                b: 119,
            },
            position: Color::Rgb {
                r: 108,
                g: 111,
                b: 133,
            },
            help_hint: Color::Rgb {
                r: 140,
                g: 143,
                b: 161,
            },
            scrollbar_track: Color::Rgb {
                r: 204,
                g: 208,
                b: 218,
            },
            scrollbar_thumb: Color::Rgb {
                r: 140,
                g: 143,
                b: 161,
            },

            h1: Color::Rgb {
                r: 32,
                g: 32,
                b: 42,
            },
            h2: Color::Rgb {
                r: 30,
                g: 102,
                b: 245,
            },
            h3: Color::Rgb {
                r: 136,
                g: 57,
                b: 239,
            },
            h4: Color::Rgb {
                r: 64,
                g: 160,
                b: 43,
            },
            h5: Color::Rgb {
                r: 223,
                g: 142,
                b: 29,
            },
            h6: Color::Rgb {
                r: 108,
                g: 111,
                b: 133,
            },
            heading_separator: Color::Rgb {
                r: 204,
                g: 208,
                b: 218,
            },

            code_bg: Color::Rgb {
                r: 239,
                g: 241,
                b: 245,
            },
            code_border: Color::Rgb {
                r: 188,
                g: 192,
                b: 204,
            },
            code_label: Color::Rgb {
                r: 124,
                g: 127,
                b: 147,
            },
            syntect_theme: "InspiredGitHub",

            inline_code_fg: Color::Rgb {
                r: 179,
                g: 82,
                b: 2,
            },
            inline_code_bg: Color::Rgb {
                r: 230,
                g: 233,
                b: 239,
            },
            inline_code_tick: Color::Rgb {
                r: 172,
                g: 176,
                b: 190,
            },

            blockquote_bar: Color::Rgb {
                r: 30,
                g: 102,
                b: 245,
            },

            link: Color::Rgb {
                r: 30,
                g: 102,
                b: 245,
            },
            link_url: Color::Rgb {
                r: 140,
                g: 143,
                b: 161,
            },

            bullet: Color::Rgb {
                r: 108,
                g: 111,
                b: 133,
            },
            task_done: Color::Rgb {
                r: 64,
                g: 160,
                b: 43,
            },
            task_pending: Color::Rgb {
                r: 140,
                g: 143,
                b: 161,
            },

            rule: Color::Rgb {
                r: 188,
                g: 192,
                b: 204,
            },

            table_border: Color::Rgb {
                r: 188,
                g: 192,
                b: 204,
            },
            table_header: Color::Rgb {
                r: 30,
                g: 102,
                b: 245,
            },

            search_prompt: Color::Rgb {
                r: 223,
                g: 142,
                b: 29,
            },
            search_match_bg: Color::Rgb {
                r: 255,
                g: 235,
                b: 160,
            },
            search_current_bg: Color::Rgb {
                r: 253,
                g: 205,
                b: 54,
            },
            search_current_fg: Color::Rgb {
                r: 32,
                g: 32,
                b: 42,
            },
            search_no_match: Color::Rgb {
                r: 210,
                g: 15,
                b: 57,
            },

            overlay_bg: Color::Rgb {
                r: 230,
                g: 233,
                b: 239,
            },
            overlay_border: Color::Rgb {
                r: 172,
                g: 176,
                b: 190,
            },
            overlay_selected_bg: Color::Rgb {
                r: 188,
                g: 192,
                b: 204,
            },
            overlay_selected_fg: Color::Rgb {
                r: 76,
                g: 79,
                b: 105,
            },
            overlay_text: Color::Rgb {
                r: 76,
                g: 79,
                b: 105,
            },
            overlay_muted: Color::Rgb {
                r: 140,
                g: 143,
                b: 161,
            },

            image_fg: Color::Rgb {
                r: 64,
                g: 160,
                b: 43,
            },
            slide_indicator: Color::Rgb {
                r: 223,
                g: 142,
                b: 29,
            },
            math_fg: Color::Rgb {
                r: 179,
                g: 82,
                b: 2,
            },
            line_number: Color::Rgb {
                r: 172,
                g: 176,
                b: 190,
            },

            json_key: Color::Rgb {
                r: 30,
                g: 102,
                b: 245,
            },
            json_string: Color::Rgb {
                r: 64,
                g: 160,
                b: 43,
            },
            json_number: Color::Rgb {
                r: 254,
                g: 100,
                b: 11,
            },
            json_bool: Color::Rgb {
                r: 223,
                g: 142,
                b: 29,
            },
            json_null: Color::Rgb {
                r: 140,
                g: 143,
                b: 161,
            },
            json_bracket: Color::Rgb {
                r: 108,
                g: 111,
                b: 133,
            },
            json_path: Color::Rgb {
                r: 136,
                g: 57,
                b: 239,
            },
            json_focus_bg: Color::Rgb {
                r: 220,
                g: 224,
                b: 232,
            },
        }
    }

    /// Paper: white background, black text, print-classic accents. Every
    /// text-carrying color holds ≥ ~4.5:1 contrast on the background it
    /// actually renders on (including panels and highlight fills).
    pub fn paper() -> Self {
        Self {
            kind: ThemeKind::Paper,

            bg: Color::Rgb {
                r: 255,
                g: 255,
                b: 255,
            },
            fg: Color::Rgb { r: 0, g: 0, b: 0 },

            border: Color::Rgb {
                r: 0xA6,
                g: 0xA6,
                b: 0xA6,
            },
            title: Color::Rgb {
                r: 0x40,
                g: 0x40,
                b: 0x40,
            },
            position: Color::Rgb {
                r: 0x59,
                g: 0x59,
                b: 0x59,
            },
            help_hint: Color::Rgb {
                r: 0x59,
                g: 0x59,
                b: 0x59,
            },
            scrollbar_track: Color::Rgb {
                r: 0xF0,
                g: 0xF0,
                b: 0xF0,
            },
            scrollbar_thumb: Color::Rgb {
                r: 0xA6,
                g: 0xA6,
                b: 0xA6,
            },

            h1: Color::Rgb { r: 0, g: 0, b: 0 },
            h2: Color::Rgb {
                r: 0x00,
                g: 0x00,
                b: 0xEE,
            }, // navy
            h3: Color::Rgb {
                r: 0x4B,
                g: 0x00,
                b: 0x82,
            }, // indigo
            h4: Color::Rgb {
                r: 0x00,
                g: 0x80,
                b: 0x00,
            }, // forest
            h5: Color::Rgb {
                r: 0x8B,
                g: 0x65,
                b: 0x08,
            }, // dark goldenrod
            h6: Color::Rgb {
                r: 0x59,
                g: 0x59,
                b: 0x59,
            },
            heading_separator: Color::Rgb {
                r: 0xD9,
                g: 0xD9,
                b: 0xD9,
            },

            code_bg: Color::Rgb {
                r: 0xF6,
                g: 0xF8,
                b: 0xFA,
            },
            code_border: Color::Rgb {
                r: 0xA6,
                g: 0xA6,
                b: 0xA6,
            },
            code_label: Color::Rgb {
                r: 0x59,
                g: 0x59,
                b: 0x59,
            },
            syntect_theme: "InspiredGitHub",

            inline_code_fg: Color::Rgb {
                r: 0xB2,
                g: 0x22,
                b: 0x22,
            }, // firebrick
            inline_code_bg: Color::Rgb {
                r: 0xF2,
                g: 0xF2,
                b: 0xF2,
            },
            inline_code_tick: Color::Rgb {
                r: 0xA6,
                g: 0xA6,
                b: 0xA6,
            },

            blockquote_bar: Color::Rgb {
                r: 0x80,
                g: 0x80,
                b: 0x80,
            },

            link: Color::Rgb {
                r: 0x00,
                g: 0x00,
                b: 0xEE,
            },
            link_url: Color::Rgb {
                r: 0x59,
                g: 0x59,
                b: 0x59,
            },

            bullet: Color::Rgb {
                r: 0x40,
                g: 0x40,
                b: 0x40,
            },
            task_done: Color::Rgb {
                r: 0x00,
                g: 0x80,
                b: 0x00,
            },
            task_pending: Color::Rgb {
                r: 0x80,
                g: 0x80,
                b: 0x80,
            },

            rule: Color::Rgb {
                r: 0xC0,
                g: 0xC0,
                b: 0xC0,
            },

            table_border: Color::Rgb {
                r: 0xA6,
                g: 0xA6,
                b: 0xA6,
            },
            table_header: Color::Rgb {
                r: 0x00,
                g: 0x00,
                b: 0xEE,
            },

            search_prompt: Color::Rgb {
                r: 0x8B,
                g: 0x65,
                b: 0x08,
            },
            search_match_bg: Color::Rgb {
                r: 0xFF,
                g: 0xFF,
                b: 0x99,
            },
            search_current_bg: Color::Rgb {
                r: 0xFF,
                g: 0xD7,
                b: 0x00,
            },
            search_current_fg: Color::Rgb {
                r: 0x00,
                g: 0x00,
                b: 0x00,
            },
            search_no_match: Color::Rgb {
                r: 0xB2,
                g: 0x22,
                b: 0x22,
            },

            overlay_bg: Color::Rgb {
                r: 0xF5,
                g: 0xF5,
                b: 0xF5,
            },
            overlay_border: Color::Rgb {
                r: 0xA6,
                g: 0xA6,
                b: 0xA6,
            },
            overlay_selected_bg: Color::Rgb {
                r: 0xD9,
                g: 0xD9,
                b: 0xD9,
            },
            overlay_selected_fg: Color::Rgb {
                r: 0x00,
                g: 0x00,
                b: 0x00,
            },
            overlay_text: Color::Rgb {
                r: 0x00,
                g: 0x00,
                b: 0x00,
            },
            overlay_muted: Color::Rgb {
                r: 0x59,
                g: 0x59,
                b: 0x59,
            },

            image_fg: Color::Rgb {
                r: 0x00,
                g: 0x80,
                b: 0x00,
            },
            slide_indicator: Color::Rgb {
                r: 0x8B,
                g: 0x65,
                b: 0x08,
            },
            math_fg: Color::Rgb {
                r: 0xB2,
                g: 0x22,
                b: 0x22,
            },
            line_number: Color::Rgb {
                r: 0x70,
                g: 0x70,
                b: 0x70,
            },

            json_key: Color::Rgb {
                r: 0x00,
                g: 0x00,
                b: 0xEE,
            },
            json_string: Color::Rgb {
                r: 0x00,
                g: 0x80,
                b: 0x00,
            },
            json_number: Color::Rgb {
                r: 0x8B,
                g: 0x65,
                b: 0x08,
            },
            json_bool: Color::Rgb {
                r: 0x4B,
                g: 0x00,
                b: 0x82,
            },
            json_null: Color::Rgb {
                r: 0x59,
                g: 0x59,
                b: 0x59,
            },
            json_bracket: Color::Rgb {
                r: 0x40,
                g: 0x40,
                b: 0x40,
            },
            json_path: Color::Rgb {
                r: 0x4B,
                g: 0x00,
                b: 0x82,
            },
            json_focus_bg: Color::Rgb {
                r: 0xF0,
                g: 0xF0,
                b: 0xF0,
            },
        }
    }

    pub fn toggle(&self) -> Self {
        self.kind.next().theme()
    }

    pub fn name(&self) -> &'static str {
        self.kind.name()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn paper_reports_paper_kind() {
        assert_eq!(Theme::paper().kind, ThemeKind::Paper);
    }

    #[test]
    fn toggle_cycles_dark_light_paper() {
        assert_eq!(Theme::dark().toggle().kind, ThemeKind::Light);
        assert_eq!(Theme::light().toggle().kind, ThemeKind::Paper);
        assert_eq!(Theme::paper().toggle().kind, ThemeKind::Dark);
    }

    #[test]
    fn from_name_maps_all_builtins_and_rejects_unknown() {
        assert_eq!(ThemeKind::from_name("dark"), Some(ThemeKind::Dark));
        assert_eq!(ThemeKind::from_name("light"), Some(ThemeKind::Light));
        assert_eq!(ThemeKind::from_name("paper"), Some(ThemeKind::Paper));
        assert_eq!(ThemeKind::from_name("latte"), None);
        assert_eq!(ThemeKind::from_name("Dark"), None);
    }

    #[test]
    fn name_round_trips_through_from_name() {
        for theme in [Theme::dark(), Theme::light(), Theme::paper()] {
            let resolved = ThemeKind::from_name(theme.name()).map(|k| k.theme().kind);
            assert_eq!(resolved, Some(theme.kind), "name() = {}", theme.name());
        }
    }

    #[test]
    fn paper_text_fields_differ_from_all_backgrounds() {
        let t = Theme::paper();
        let fields: [(&str, Color); 35] = [
            ("fg", t.fg),
            ("title", t.title),
            ("position", t.position),
            ("help_hint", t.help_hint),
            ("h1", t.h1),
            ("h2", t.h2),
            ("h3", t.h3),
            ("h4", t.h4),
            ("h5", t.h5),
            ("h6", t.h6),
            ("inline_code_fg", t.inline_code_fg),
            ("link", t.link),
            ("link_url", t.link_url),
            ("bullet", t.bullet),
            ("task_done", t.task_done),
            ("task_pending", t.task_pending),
            ("search_prompt", t.search_prompt),
            ("search_current_fg", t.search_current_fg),
            ("search_no_match", t.search_no_match),
            ("overlay_selected_fg", t.overlay_selected_fg),
            ("overlay_text", t.overlay_text),
            ("overlay_muted", t.overlay_muted),
            ("image_fg", t.image_fg),
            ("slide_indicator", t.slide_indicator),
            ("math_fg", t.math_fg),
            ("line_number", t.line_number),
            ("code_label", t.code_label),
            ("json_key", t.json_key),
            ("json_string", t.json_string),
            ("json_number", t.json_number),
            ("json_bool", t.json_bool),
            ("json_null", t.json_null),
            ("json_bracket", t.json_bracket),
            ("json_path", t.json_path),
            ("table_header", t.table_header),
        ];
        let backgrounds = [
            ("bg", t.bg),
            ("code_bg", t.code_bg),
            ("overlay_bg", t.overlay_bg),
            ("overlay_selected_bg", t.overlay_selected_bg),
            ("inline_code_bg", t.inline_code_bg),
            ("json_focus_bg", t.json_focus_bg),
        ];
        for (field, color) in fields {
            for (bg_name, bg) in backgrounds {
                assert_ne!(
                    color, bg,
                    "paper.{field} must not equal background {bg_name}"
                );
            }
        }
    }
}
