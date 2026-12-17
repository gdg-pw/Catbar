use crossterm::event::{KeyCode::{self}, KeyEvent, KeyEventKind};

pub struct App {
    pub input: String,
    pub history: Vec<String>,
    pub cursor: usize,
}

impl App {
    pub fn new() -> Self {
        App { input: String::new(), history: Vec::new(), cursor: 0}
    }

    fn byte_index(&self) -> usize {
        self.input.char_indices().nth(self.cursor).map(|(i, _)| i).unwrap_or(self.input.len())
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
                self.history.push(text);
                self.cursor = 0;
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
            _ => {}
        }
    }
}