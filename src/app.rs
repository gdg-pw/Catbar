
use crossterm::event::{KeyCode, KeyEvent, KeyEventKind, MouseEvent, MouseEventKind};

use crate::app::Entry::{Input, Output};
use crate::functions::base::{help, setup};

const SCROLL_STEPS: usize = 5;
const MOUSE_SCROLL_STEPS: usize = 2;
const SWAP_SCROLL_DIR: bool = false;

pub enum Entry {
    Input(String),
    Output(String)
}

pub struct App {
    pub input: String,
    pub history: Vec<Entry>,
    pub cursor: usize,
    pub scroll: usize,
}

impl App {
    pub fn new() -> Self {
        App { input: String::new(), history: Vec::new(), cursor: 0, scroll: 0}
    }

    fn byte_index(&self) -> usize {
        self.input.char_indices().nth(self.cursor).map(|(i, _)| i).unwrap_or(self.input.len())
    }

    pub fn handle_mouse(&mut self, mouse:MouseEvent) {
        match mouse.kind {
            MouseEventKind::ScrollUp => {
                match SWAP_SCROLL_DIR {
                    true => {self.scroll = self.scroll.saturating_sub(MOUSE_SCROLL_STEPS)},
                    false => {self.scroll = self.scroll.saturating_add(MOUSE_SCROLL_STEPS)}
                }
            },
            MouseEventKind::ScrollDown => {
                match SWAP_SCROLL_DIR {
                    false => {self.scroll = self.scroll.saturating_sub(MOUSE_SCROLL_STEPS)},
                    true => {self.scroll = self.scroll.saturating_add(MOUSE_SCROLL_STEPS)}
                }
            },
            _ => {}
        }
    }

    pub fn handle_key(&mut self, key: KeyEvent) {
        if key.kind != KeyEventKind::Press {return}
        match key.code {
            KeyCode::Backspace => {
                if self.cursor == 0 {return}
                self.cursor -= 1;
                self.input.remove(self.byte_index());
            },
            KeyCode::Enter => {
                if self.input.is_empty() {return}
                let text = std::mem::take(&mut self.input);
                self.process_function(text);
                self.cursor = 0;
                self.scroll = 0;
            },
            KeyCode::Char(ch) => {
                self.input.insert(self.byte_index(), ch);
                self.cursor += 1
            },
            KeyCode::Left => {
                self.cursor = self.cursor.saturating_sub(1)
            },
            KeyCode::Right => {
                self.cursor = self.input.chars().count().min(self.cursor+1)
            },
            KeyCode::PageDown => {
                match SWAP_SCROLL_DIR {
                    false => {self.scroll = self.scroll.saturating_sub(SCROLL_STEPS)},
                    true => {self.scroll = self.scroll.saturating_add(SCROLL_STEPS)}
                }
            }
            KeyCode::PageUp => {
                match SWAP_SCROLL_DIR {
                    true => {self.scroll = self.scroll.saturating_sub(SCROLL_STEPS)},
                    false => {self.scroll = self.scroll.saturating_add(SCROLL_STEPS)}
                }
            }
            _ => {}
        }
    }

    fn process_function(&mut self, query: String) {
        let (command, args) = query.split_once(' ').unwrap_or((&query, ""));
        let out = match command {
            "/help" => { help(args)},
            "/setup" => { setup(args)},
            _ => {
                self.test(&query)
            }
        };
        self.history.push(Input(query));
        self.history.push(Output(out));
    }

    fn test(&self, text: &str) -> String {
        String::from(text)
    }
}