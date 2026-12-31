use crate::calculator::Inputs;
use app::App;
use crossterm::event::{self, Event};
use ratatui::DefaultTerminal;
use std::io;

mod app;
mod chart;
mod comparison;
mod input;
mod layout;
mod result;
#[cfg(test)]
mod tests;

pub fn run(inputs: Option<Inputs>) -> io::Result<()> {
    let mut terminal = match ratatui::try_init() {
        Ok(terminal) => terminal,
        Err(error) => {
            let _ = ratatui::try_restore();
            return Err(error);
        }
    };
    let result = event_loop(&mut terminal, App::new(inputs));
    result.and(ratatui::try_restore())
}

fn event_loop(terminal: &mut DefaultTerminal, mut app: App) -> io::Result<()> {
    loop {
        terminal.draw(|frame| layout::draw(frame, &app))?;
        if matches!(event::read()?, Event::Key(key) if app.key(key)) {
            return Ok(());
        }
    }
}
