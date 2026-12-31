use crate::calculator::{Inputs, parse_number};
use crossterm::event::{KeyCode, KeyEvent, KeyEventKind, KeyModifiers};

const STEPS: [f64; 4] = [0.01, 0.1, 0.1, 0.25];

pub(super) struct App {
    pub(super) fields: [String; 4],
    pub(super) focus: usize,
    pub(super) cursor: usize,
    pub(super) replace: bool,
}

impl App {
    pub(super) fn new(inputs: Option<Inputs>) -> Self {
        let fields = match inputs {
            Some(inputs) => [
                inputs.current_rate,
                inputs.fx_rate_percent,
                inputs.cny_rate_percent,
                inputs.years,
            ]
            .map(|number| number.to_string()),
            None => ["", "", "0", "1"].map(str::to_owned),
        };
        Self {
            cursor: fields[0].len(),
            fields,
            focus: 0,
            replace: true,
        }
    }

    pub(super) fn value(&self, index: usize) -> Option<f64> {
        parse_number(&self.fields[index], index == 0 || index == 3)
    }

    pub(super) fn inputs(&self) -> Option<Inputs> {
        Some(Inputs {
            current_rate: self.value(0)?,
            fx_rate_percent: self.value(1)?,
            cny_rate_percent: self.value(2)?,
            years: self.value(3)?,
        })
    }

    fn select(&mut self, offset: usize) {
        self.focus = (self.focus + offset) % self.fields.len();
        self.cursor = self.fields[self.focus].len();
        self.replace = true;
    }

    fn step(&mut self, increase: bool) {
        let step = STEPS[self.focus];
        let value = self.value(self.focus).unwrap_or(0.0);
        let next = if increase { value + step } else { value - step };
        if !next.is_finite() || (next <= 0.0 && matches!(self.focus, 0 | 3)) {
            return;
        }
        let field = &mut self.fields[self.focus];
        *field = format!("{:.10}", next.max(0.0))
            .trim_end_matches('0')
            .trim_end_matches('.')
            .to_owned();
        self.cursor = field.len();
        self.replace = true;
    }

    pub(super) fn key(&mut self, key: KeyEvent) -> bool {
        if key.kind == KeyEventKind::Release {
            return false;
        }
        let ctrl = key.modifiers.contains(KeyModifiers::CONTROL);
        let field = &mut self.fields[self.focus];
        match key.code {
            KeyCode::Esc | KeyCode::Char('q' | 'Q') => return true,
            KeyCode::Char('c') if ctrl => return true,
            KeyCode::Char('a') if ctrl => self.replace = true,
            KeyCode::Char('r' | 'R') => *self = Self::new(None),
            KeyCode::BackTab => self.select(self.fields.len() - 1),
            KeyCode::Tab | KeyCode::Enter => self.select(1),
            KeyCode::Up => self.step(true),
            KeyCode::Down => self.step(false),
            KeyCode::Left => {
                self.cursor = self.cursor.saturating_sub(1);
                self.replace = false;
            }
            KeyCode::Right => {
                self.cursor = (self.cursor + 1).min(field.len());
                self.replace = false;
            }
            KeyCode::Home => {
                self.cursor = 0;
                self.replace = false;
            }
            KeyCode::End => {
                self.cursor = field.len();
                self.replace = false;
            }
            KeyCode::Backspace | KeyCode::Delete if self.replace => {
                field.clear();
                self.cursor = 0;
                self.replace = false;
            }
            KeyCode::Backspace if self.cursor > 0 => {
                self.cursor -= 1;
                field.remove(self.cursor);
            }
            KeyCode::Delete if self.cursor < field.len() => {
                field.remove(self.cursor);
            }
            KeyCode::Char(ch) if !ctrl && (ch.is_ascii_digit() || ".eE+-".contains(ch)) => {
                if self.replace {
                    field.clear();
                    self.cursor = 0;
                    self.replace = false;
                }
                field.insert(self.cursor, ch);
                self.cursor += 1;
            }
            _ => {}
        }
        false
    }
}
