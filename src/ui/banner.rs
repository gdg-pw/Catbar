use std::sync::LazyLock;

use ratatui::{
    style::{Color, Modifier, Style},
    text::{Line, Span},
};

use super::theme::{DIM, TEXT};

const CAT: Color = Color::Rgb(240, 128, 40);
const PANEL: Color = Color::Rgb(95, 97, 106);

const TEXT_ROWS: u16 = 4; // blank above the picture + blank, info line, blank below it
const MIN_PICTURE_WIDTH: u16 = 40; // narrower than this: text only

/// The picture, read from banner.txt at compile time and parsed once.
static PICTURE: LazyLock<Picture> = LazyLock::new(|| Picture::parse(include_str!("banner.txt")));

/// Colour for each pixel letter in banner.txt. Add a letter here to use it in the picture.
fn color_of(ch: char) -> Option<Color> {
    match ch {
        'B' => Some(Color::Rgb(150, 152, 160)), // bar counter
        'S' => Some(Color::Rgb(205, 207, 215)), // stools
        'C' => Some(CAT),
        'e' => Some(Color::Rgb(30, 30, 34)), // cat eyes
        'D' => Some(Color::Rgb(45, 165, 235)), // drinks
        _ => None,
    }
}

/// Thin line characters for banner.txt's line symbols.
fn glyph_of(ch: char) -> Option<char> {
    match ch {
        '|' => Some('┃'),
        '/' => Some('╱'),
        '\\' => Some('╲'),
        _ => None,
    }
}

/// Main menu: empty line, the picture, then the version/help line.
/// Fills `height` rows, so it covers the history area when the app starts.
pub fn banner(width: u16, height: u16) -> Vec<Line<'static>> {
    let mut lines = vec![Line::default()];

    if width >= MIN_PICTURE_WIDTH {
        let picture = &*PICTURE;
        let free_rows = height.saturating_sub(TEXT_ROWS) as usize;
        lines.extend(std::iter::repeat_n(Line::default(), free_rows.saturating_sub(picture.rows())));
        lines.extend(picture.lines(width as usize));
    }

    let dim = Style::new().fg(DIM);
    lines.push(Line::default());
    lines.push(Line::from(vec![
        Span::styled("  CATBAR", Style::new().fg(CAT).add_modifier(Modifier::BOLD)),
        Span::styled(concat!(" v", env!("CARGO_PKG_VERSION")), dim),
        Span::styled("   ·   ", dim),
        Span::styled("Enter to send · PgUp/PgDn or wheel to scroll · Esc to quit", Style::new().fg(TEXT)),
    ]));
    lines.push(Line::default());
    lines
}

/// Square pixels, two per terminal cell (one above the other, drawn with "▀"),
/// plus optional thin line characters for cells that have no pixels.
struct Picture {
    w: usize,
    h: usize,
    px: Vec<Option<Color>>,
    glyphs: Vec<Option<char>>,
}

impl Picture {
    fn parse(text: &str) -> Self {
        let rows: Vec<&str> = text
            .lines()
            .filter(|line| !line.starts_with(';'))
            .collect();
        let w = rows.iter().map(|r| r.chars().count()).max().unwrap_or(0);
        let h = rows.len().next_multiple_of(2);

        let mut picture = Picture { w, h, px: vec![None; w * h], glyphs: vec![None; w * h / 2] };
        for (y, row) in rows.iter().enumerate() {
            for (x, ch) in row.chars().enumerate() {
                if let Some(color) = color_of(ch) {
                    picture.px[y * w + x] = Some(color);
                } else if let Some(glyph) = glyph_of(ch) {
                    picture.glyphs[(y / 2) * w + x] = Some(glyph);
                }
            }
        }
        picture
    }

    fn rows(&self) -> usize {
        self.h / 2
    }

    /// The picture as terminal lines, right-aligned in `width` columns
    /// (cut off on the left if the terminal is narrower than the picture).
    fn lines(&self, width: usize) -> Vec<Line<'static>> {
        let pad = width.saturating_sub(self.w);
        let first_x = self.w.saturating_sub(width);
        (0..self.rows())
            .map(|row| {
                let mut spans = vec![Span::raw(" ".repeat(pad))];
                spans.extend((first_x..self.w).map(|x| self.cell(x, row)));
                Line::from(spans)
            })
            .collect()
    }

    fn cell(&self, x: usize, row: usize) -> Span<'static> {
        let top = self.px[row * 2 * self.w + x];
        let bottom = self.px[(row * 2 + 1) * self.w + x];
        match (top, bottom) {
            (None, None) => match self.glyphs[row * self.w + x] {
                Some(glyph) => Span::styled(glyph.to_string(), Style::new().fg(PANEL)),
                None => Span::raw(" "),
            },
            (Some(t), None) => Span::styled("▀", Style::new().fg(t)),
            (None, Some(b)) => Span::styled("▄", Style::new().fg(b)),
            (Some(t), Some(b)) if t == b => Span::styled("█", Style::new().fg(t)),
            (Some(t), Some(b)) => Span::styled("▀", Style::new().fg(t).bg(b)),
        }
    }
}
