use std::sync::LazyLock;

use ratatui::{
    style::{Color, Modifier, Style},
    text::{Line, Span},
};

const CAT: Color = Color::Rgb(240, 128, 40);
const PANEL: Color = Color::Rgb(95, 97, 106);
const PAPER: Color = Color::Rgb(222, 208, 180);
const INK: Color = Color::Rgb(110, 52, 30);
const TEXT_DEFAULT: Color = Color::Rgb(127, 127, 127);

const TOP_ROWS: u16 = 1; // empty line above the picture
const MIN_PICTURE_WIDTH: u16 = 40; // narrower than this: text only

/// The picture, read from banner.txt at compile time and parsed once.
static PICTURE: LazyLock<Picture> = LazyLock::new(|| Picture::parse(include_str!("banner.txt")));

/// Colour for each pixel letter in banner.txt. Add a letter here to use it in the picture.
fn color_of(ch: char) -> Option<Color> {
    let rgb = |hex: u32| Some(Color::Rgb((hex >> 16) as u8, (hex >> 8) as u8, hex as u8));
    match ch {
        // poster
        'W' => rgb(0x78_52_36), // frame
        'P' | '#' => Some(PAPER), // paper ('#' = text slot)
        'T' => Some(INK),       // title
        'C' => Some(CAT),       // cat
        'e' => rgb(0x1E_1E_22), // eyes, nails
        // bar
        'f' => rgb(0x96_42_53), // top
        'B' => rgb(0x88_3C_4B), // front
        'b' => rgb(0x57_29_4B), // shadow
        'd' => rgb(0x47_22_3E), // deep shadow
        'l' => rgb(0x76_35_41), // legs
        // cats, light to dark
        'm' => rgb(0xEE_77_48),
        'c' => rgb(0xE3_69_56),
        'q' => rgb(0xE0_70_44),
        'h' => rgb(0xCE_60_4F),
        'g' => rgb(0xBA_61_56), // also the shelf
        'i' => rgb(0xA6_54_4A), // also the shelf
        't' => rgb(0xF5_A8_8A), // tail tip
        'u' => rgb(0x0C_39_1C), // eyes
        // bartender
        'p' => rgb(0x17_1B_51), // suit
        'r' => rgb(0xEE_E5_E5), // shirt
        'v' => rgb(0xF3_14_14), // bow tie
        // things
        'k' => rgb(0xFF_B5_70), // lamps
        'j' => rgb(0xF2_EE_E3), // milk, labels
        'n' => rgb(0x8F_AB_BC), // glass
        'S' => rgb(0x7E_7E_8F), // stools
        's' => rgb(0x70_70_81), // stools, dark
        // mostly for the text layer
        'x' => rgb(0x7F_7F_7F), // lamp cords
        'w' => rgb(0xE3_88_79), // marker pink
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

const VERSION: &str = concat!("v", env!("CARGO_PKG_VERSION"));

/// Main menu: empty line and the picture filling `height` rows.
pub fn banner(width: u16, height: u16) -> Vec<Line<'static>> {
    let mut lines = vec![Line::default(); TOP_ROWS as usize];

    if width >= MIN_PICTURE_WIDTH {
        let picture = &*PICTURE;
        let free_rows = height.saturating_sub(TOP_ROWS) as usize;
        lines.extend(std::iter::repeat_n(Line::default(), free_rows.saturating_sub(picture.rows())));
        lines.extend(picture.lines(width as usize, &[VERSION]));
    } else {
        lines.push(Line::from(vec![
            Span::styled("CATBAR ", Style::new().fg(CAT).add_modifier(Modifier::BOLD)),
            Span::raw(VERSION),
        ]));
    }
    lines
}

/// Square pixels, two per terminal cell (one above the other, drawn with "▀"),
/// plus optional thin line characters for cells that have no pixels
/// text slots ('#' runs) that get text written into them,
/// and a text layer of characters drawn on top of the pixels.
struct Picture {
    w: usize,
    h: usize,
    px: Vec<Option<Color>>,
    glyphs: Vec<Option<char>>,
    slots: Vec<(usize, usize, usize)>, // (terminal row, first x, length)
    text: Vec<Option<(char, Color)>>,  // one per terminal cell
}

impl Picture {
    fn parse(file: &str) -> Self {
        let mut sections: [Vec<&str>; 3] = Default::default(); // pixels, text, text colours
        let mut section = 0;
        for line in file.lines().filter(|line| !line.starts_with(';')) {
            match line.trim() {
                "= text" => section = 1,
                "= text colours" => section = 2,
                _ => sections[section].push(line),
            }
        }
        let [rows, text_rows, color_rows] = sections;
        let w = rows.iter().map(|r| r.chars().count()).max().unwrap_or(0);
        let h = rows.len().next_multiple_of(2);

        let mut picture = Picture {
            w,
            h,
            px: vec![None; w * h],
            glyphs: vec![None; w * h / 2],
            slots: Vec::new(),
            text: vec![None; w * h / 2],
        };
        for (row, line) in text_rows.iter().enumerate().take(h / 2) {
            let colors: Vec<char> = color_rows.get(row).map_or(Vec::new(), |c| c.chars().collect());
            for (x, ch) in line.chars().enumerate().take(w) {
                if ch != '.' {
                    let color = colors.get(x).copied().and_then(color_of).unwrap_or(TEXT_DEFAULT);
                    picture.text[row * w + x] = Some((ch, color));
                }
            }
        }
        for (y, row) in rows.iter().enumerate() {
            if y % 2 == 0 {
                let mut run: Option<usize> = None;
                for (x, ch) in row.chars().chain(std::iter::once('.')).enumerate() {
                    match (ch == '#', run) {
                        (true, None) => run = Some(x),
                        (false, Some(start)) => {
                            picture.slots.push((y / 2, start, x - start));
                            run = None;
                        }
                        _ => {}
                    }
                }
            }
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
    /// `texts` go into the text slots in order, centred.
    fn lines(&self, width: usize, texts: &[&str]) -> Vec<Line<'static>> {
        let pad = width.saturating_sub(self.w);
        let first_x = self.w.saturating_sub(width);
        let text_style = Style::new().fg(INK).bg(PAPER).add_modifier(Modifier::BOLD);
        (0..self.rows())
            .map(|row| {
                let mut cells: Vec<Span> = (0..self.w).map(|x| self.cell(x, row)).collect();
                for (&(slot_row, start, len), text) in self.slots.iter().zip(texts) {
                    if slot_row != row {
                        continue;
                    }
                    let chars: Vec<char> = text.chars().take(len).collect();
                    let offset = start + (len - chars.len()) / 2;
                    for (i, ch) in chars.into_iter().enumerate() {
                        cells[offset + i] = Span::styled(ch.to_string(), text_style);
                    }
                }
                let mut spans = vec![Span::raw(" ".repeat(pad))];
                spans.extend(cells.drain(first_x..));
                Line::from(spans)
            })
            .collect()
    }

    fn cell(&self, x: usize, row: usize) -> Span<'static> {
        let top = self.px[row * 2 * self.w + x];
        let bottom = self.px[(row * 2 + 1) * self.w + x];
        if let Some((ch, fg)) = self.text[row * self.w + x] {
            let style = Style::new().fg(fg);
            return Span::styled(ch.to_string(), match top.or(bottom) {
                Some(bg) => style.bg(bg),
                None => style,
            });
        }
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
