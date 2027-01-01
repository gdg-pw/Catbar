
use std::sync::mpsc::{self, Receiver, TryRecvError};
use std::time::{Duration, Instant};

use crossterm::event::{KeyCode, KeyEvent, KeyEventKind, KeyModifiers, MouseEvent, MouseEventKind};

use crate::app::Entry::{Error, Input, Output, Response};
use crate::config::load_config;
use crate::functions::model::{ask_model, model};
use crate::functions::{COMMANDS, git};
use crate::functions::base::{clear, help, setup};

const SCROLL_STEPS: usize = 5;
const MOUSE_SCROLL_STEPS: usize = 2;
const SWAP_SCROLL_DIR: bool = false;

fn subsequence_matcher(query: &str, template: &str) -> bool {
    let query: Vec<char> = query.chars().collect();
    let mut ptr: usize = 0;
    for ch in template.chars() {
        if ch == ' ' && ptr == 1 { return false}
        if ptr >= query.len() { return true}
        if ch == query[ptr] { ptr += 1;}
    };

    ptr >= query.len()
}

pub struct TokenUsage {
    pub input: u64,
    pub output: u64
}

pub struct ModelResponse {
    pub message: String,
    pub elapsed: Duration,
    /// None if the model doesn't report its usage.
    pub tokens: Option<TokenUsage>
}

pub enum Entry {
    Input(String),
    Output(String),
    Error(String),
    /// The model's name and its answer.
    Response(String, ModelResponse)
}

pub struct MenuItem {
    pub label: String,
    pub command: String
}

impl MenuItem {
    pub fn from(label: &str, command: &str) -> MenuItem {
        MenuItem {
            label: String::from(label),
            command: String::from(command)
        }
    }
}

pub struct Menu {
    pub title: String,
    pub items: Vec<MenuItem>,
    pub selected: usize
}

/// A question the righthand model is still answering.
pub struct Pending {
    pub model: String,
    pub started: Instant,
    answer: Receiver<Result<ModelResponse, String>>
}

pub struct App {
    pub input: String,
    pub history: Vec<Entry>,
    pub cursor: usize,
    pub scroll: usize,
    pub menu: Option<Menu>,
    pub maxscroll: usize,
    pub quit: bool,
    cmdhst: Vec<String>,
    cmdptr: usize,
    inputtemp: String,
    pub suggestions: Vec<usize>,
    pub suggestion_sel: usize,
    /// Name of the model that answers typed messages.
    pub righthand: Option<String>,
    pub pending: Option<Pending>
}

impl App {
    pub fn new() -> Self {
        let (config, error) = load_config();

        App { 
            input: String::new(), 
            history: error.into_iter().map(Error).collect(), 
            cursor: 0, 
            scroll: 0, 
            menu: Option::None,
            maxscroll: 0,
            quit: false,
            cmdhst: Vec::new(),
            cmdptr: 0,
            inputtemp: String::new(),
            suggestions: Vec::new(),
            suggestion_sel: 0,
            righthand: config.righthand,
            pending: None
        }
    }

    fn byte_index(&self) -> usize {
        self.input.char_indices().nth(self.cursor).map(|(i, _)| i).unwrap_or(self.input.len())
    }

    fn update_selection(&mut self) {
        self.suggestions.clear();
        if !self.input.starts_with("/") { return}

        self.suggestion_sel = 0;
        for (index, command) in COMMANDS.iter().enumerate() {
            if subsequence_matcher(self.input.trim(), command.0) {
                self.suggestions.push(index);
            }
        }
    }

    pub fn handle_mouse(&mut self, mouse:MouseEvent) {
        match mouse.kind {
            MouseEventKind::ScrollUp => {
                match SWAP_SCROLL_DIR {
                    true => {self.scroll = self.scroll.saturating_sub(MOUSE_SCROLL_STEPS)},
                    false => {self.scroll = self.scroll.saturating_add(MOUSE_SCROLL_STEPS)}
                };
                self.scroll = self.scroll.min(self.maxscroll);
            },
            MouseEventKind::ScrollDown => {
                match SWAP_SCROLL_DIR {
                    false => {self.scroll = self.scroll.saturating_sub(MOUSE_SCROLL_STEPS)},
                    true => {self.scroll = self.scroll.saturating_add(MOUSE_SCROLL_STEPS)}
                };
                self.scroll = self.scroll.min(self.maxscroll);
            },
            _ => {}
        }
    }

    fn handle_menus(&mut self, key: KeyEvent) {
        let Some(menu) = &mut self.menu else { return };

        let command = menu.items[menu.selected].command.clone();

        match key.code {
            KeyCode::Enter => {
                self.menu = Option::None;
                self.process_function(command);
            },
            KeyCode::Tab => {
                self.menu = Option::None;
                self.process_function(command);
            },
            KeyCode::Esc => {
                self.menu = Option::None;
            },
            KeyCode::PageUp => {
                menu.selected = menu.selected.saturating_sub(1);
            },
            KeyCode::PageDown => {
                menu.selected = menu.selected.saturating_add(1);
                menu.selected = menu.selected.min(menu.items.len()-1);
            },
            KeyCode::Up => {
                menu.selected = menu.selected.saturating_sub(1);
            },
            KeyCode::Down => {
                menu.selected = menu.selected.saturating_add(1);
                menu.selected = menu.selected.min(menu.items.len()-1);
            },
            _ => {}
        }
    }

    pub fn handle_key(&mut self, key: KeyEvent) {
        if key.kind != KeyEventKind::Press {return}

        if self.menu.is_some() { return self.handle_menus(key);}

        match key.code {
            KeyCode::Char('q') if key.modifiers.contains(KeyModifiers::CONTROL) => {
                self.quit = true;
            },
            KeyCode::Backspace => {
                if self.cursor == 0 {return}
                self.cursor -= 1;
                self.input.remove(self.byte_index());
                self.update_selection();
            },
            KeyCode::Enter => {
                // One question at a time: Enter does nothing until the answer arrives.
                if self.pending.is_some() { return}
                if self.suggestions.len() > 0 {
                    self.input = String::from(COMMANDS[self.suggestions[self.suggestion_sel]].0);
                    self.suggestion_sel = 0;
                    self.cursor = self.input.chars().count();
                    self.suggestions.clear();
                    return;
                }
                if self.input.is_empty() {return}
                let text = std::mem::take(&mut self.input);
                self.process_function(text);
                self.cursor = 0;
                self.scroll = 0;
                self.cmdptr = 0;
                self.suggestions.clear();
                self.suggestion_sel = 0;
            },
            KeyCode::Esc => {
                if self.input.is_empty() {return}
                std::mem::take(&mut self.input);
                self.cursor = 0;
                self.cmdptr = 0;
                self.suggestions.clear();
                self.suggestion_sel = 0;
            },
            KeyCode::Char(ch) => {
                self.input.insert(self.byte_index(), ch);
                self.cursor += 1;
                self.update_selection();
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
                };
                self.scroll = self.scroll.min(self.maxscroll);
            },
            KeyCode::PageUp => {
                match SWAP_SCROLL_DIR {
                    true => {self.scroll = self.scroll.saturating_sub(SCROLL_STEPS)},
                    false => {self.scroll = self.scroll.saturating_add(SCROLL_STEPS)}
                };
                self.scroll = self.scroll.min(self.maxscroll);
            },
            KeyCode::Up => {
                if self.suggestions.len() > 0 {
                    self.suggestion_sel = self.suggestion_sel.saturating_sub(1);
                    return
                }
                if self.cmdptr == 0 { self.inputtemp = self.input.clone();}           
                self.cmdptr += 1;
                self.cmdptr = self.cmdptr.min(self.cmdhst.len());
                if self.cmdptr > 0 {
                    self.input = self.cmdhst[self.cmdhst.len().saturating_sub(self.cmdptr)].clone();
                    self.cursor = self.input.chars().count();
                }
            },
            KeyCode::Down => {
                if self.suggestions.len() > 0 {
                    self.suggestion_sel += 1;
                    self.suggestion_sel = self.suggestion_sel.min(self.suggestions.len()-1);
                    return
                } 
                self.cmdptr = self.cmdptr.saturating_sub(1);
                if self.cmdptr > 0 {
                    self.input = self.cmdhst[self.cmdhst.len().saturating_sub(self.cmdptr)].clone();
                }
                else {
                    self.input = self.inputtemp.clone();
                }
                self.cursor = self.input.chars().count();
            },
            KeyCode::Delete => {
                std::mem::take(&mut self.input);
                self.cursor = 0;
                if self.input.is_empty() {return}
                self.cmdptr = 0;
                self.suggestions.clear();
                self.suggestion_sel = 0;
            },
            KeyCode::Tab => {
                if self.suggestions.len() == 0 {return;}
                self.input = String::from(COMMANDS[self.suggestions[self.suggestion_sel]].0);
                self.suggestion_sel = 0;
                self.cursor = self.input.chars().count();
                self.suggestions.clear();
            }
            _ => {}
        }
    }

    fn process_function(&mut self, query: String) {
        if !query.starts_with('/') { return self.ask(query)}

        let (command, args) = query.split_once(' ').unwrap_or((&query, ""));
        let result = match command {
            "/help" => help(args, self).map(Output),
            "/setup" => setup(args).map(Output),
            "/clear" => clear(self).map(Output),
            "/model" => model(args, self).map(Output),
            "/gitinit" => git::init().map(Output),
            _ => Err(format!("Unknown command: {command}")),
        };
        let entry = match result {
            // Menus and /clear have nothing to print.
            Ok(Output(out)) if out.is_empty() => return,
            Ok(entry) => entry,
            Err(message) => Error(message),
        };
        if query.is_empty() { return}
        self.cmdhst.push(query.clone());
        self.history.push(Input(query));
        self.history.push(entry);
    }

    /// Sends a message to the righthand model. The answer arrives later, in `check_answer`.
    fn ask(&mut self, message: String) {
        self.cmdhst.push(message.clone());
        self.history.push(Input(message.clone()));
        let Some(name) = self.righthand.clone() else {
            self.history.push(Error(String::from("No righthand model yet. Pick one with /model righthand")));
            return
        };
        let (sender, answer) = mpsc::channel();
        let model = name.clone();
        std::thread::spawn(move || {
            // Sending only fails if the app has already closed.
            let _ = sender.send(ask_model(&name, &message));
        });
        self.pending = Some(Pending { model, started: Instant::now(), answer });
    }

    /// Moves a finished answer into the history. Called on every pass of the main loop.
    pub fn check_answer(&mut self) {
        let Some(pending) = &self.pending else { return };
        let entry = match pending.answer.try_recv() {
            Ok(Ok(response)) => Response(pending.model.clone(), response),
            Ok(Err(message)) => Error(message),
            Err(TryRecvError::Empty) => return,
            Err(TryRecvError::Disconnected) => Error(format!("{} stopped without answering.", pending.model)),
        };
        self.pending = None;
        self.history.push(entry);
    }
}