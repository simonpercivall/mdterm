use std::ops::Range;

use unicode_segmentation::UnicodeSegmentation;
use unicode_width::UnicodeWidthStr;

use crate::style::{Line, LineMeta};

/// A cell in the wrapped document, independent of scrolling and the viewer frame.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(super) struct Cell {
    pub line: usize,
    pub column: usize,
}

#[derive(Default)]
pub(super) enum Gesture {
    #[default]
    Idle,
    Pressed(Cell),
    Dragging {
        anchor: Cell,
        focus: Cell,
    },
}

impl Gesture {
    pub fn drag_to(&mut self, cell: Cell) {
        match *self {
            Self::Idle => {}
            Self::Pressed(anchor) | Self::Dragging { anchor, .. } => {
                *self = Self::Dragging {
                    anchor,
                    focus: cell,
                };
            }
        }
    }

    pub fn selection(&self) -> Option<Selection> {
        let Self::Dragging { anchor, focus } = *self else {
            return None;
        };
        Some(Selection {
            start: anchor.min(focus),
            end: anchor.max(focus),
        })
    }
}

pub(super) struct Selection {
    start: Cell,
    end: Cell,
}

impl Selection {
    /// Mouse endpoints are inclusive display cells. Highlighting and copying
    /// both need the corresponding range of whole characters.
    pub fn characters(&self, index: usize, line: &Line) -> Option<Range<usize>> {
        if !(self.start.line..=self.end.line).contains(&index) {
            return None;
        }
        let mut cell = Cell {
            line: index,
            column: 0,
        };
        let mut offset = 0;
        let mut range = None;
        for span in &line.spans {
            if span.style.code_frame {
                cell.column += span.text.width();
                offset += span.text.chars().count();
                continue;
            }
            for grapheme in span.text.graphemes(true) {
                if cell > self.end {
                    return range;
                }
                let next = offset + grapheme.chars().count();
                cell.column += grapheme.width();
                if cell > self.start {
                    range.get_or_insert(offset..next).end = next;
                }
                offset = next;
            }
        }
        range
    }

    pub fn text(&self, lines: &[Line]) -> String {
        let mut text = String::new();
        let selected = &lines[self.start.line..=self.end.line];
        let mut first = true;
        for (i, line) in selected.iter().enumerate() {
            // A narrow pane can wrap the right border onto a row of its own.
            // Real blank code lines retain CodeContent on their first row.
            if matches!(line.meta, LineMeta::None)
                && !line.spans.is_empty()
                && line.spans.iter().all(|span| span.style.code_frame)
            {
                continue;
            }
            if !first {
                text.push('\n');
            }
            first = false;
            if let Some(range) = self.characters(self.start.line + i, line) {
                let chars = line.spans.iter().flat_map(|span| span.text.chars());
                text.extend(chars.skip(range.start).take(range.len()));
            }
        }
        text
    }
}
