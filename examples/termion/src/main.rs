use ratatui::{
    Terminal,
    backend::TermionBackend,
    layout::{Constraint, Layout},
    text::Line,
};
use ratatui_input_manager::{KeyMap, TermionBackend as InputBackend, keymap, widgets::HelpBar};
use std::io::{self, stdout};
use termion::{event::Key, input::TermRead, raw::IntoRawMode};

#[derive(Default)]
struct App {
    counter: i32,
    quit: bool,
}

#[keymap(backend = "termion")]
impl App {
    /// Increment the counter
    #[keybind(pressed(key = Key::Char('+')))]
    fn increment(&mut self) {
        self.counter += 1;
    }

    /// Decrement the counter
    #[keybind(pressed(key = Key::Char('-')))]
    fn decrement(&mut self) {
        self.counter -= 1;
    }

    /// Quit
    #[keybind(pressed(key = Key::Char('q')))]
    #[keybind(pressed(key = Key::Esc))]
    fn quit(&mut self) {
        self.quit = true;
    }
}

fn main() -> io::Result<()> {
    let output = stdout().into_raw_mode()?;
    let mut terminal = Terminal::new(TermionBackend::new(output))?;
    terminal.clear()?;
    let mut app = App::default();
    let mut events = io::stdin().events();
    loop {
        terminal.draw(|frame| {
            let [counter, help] =
                Layout::vertical([Constraint::Fill(1), Constraint::Length(1)]).areas(frame.area());
            frame.render_widget(
                Line::from(format!("Counter: {}", app.counter)).centered(),
                counter,
            );
            frame.render_widget(HelpBar::new(<App as KeyMap<InputBackend>>::KEYBINDS), help);
        })?;
        match events.next() {
            Some(Ok(event)) => {
                app.handle(&event);
            }
            Some(Err(error)) => return Err(error),
            None => break,
        }
        if app.quit {
            break;
        }
    }
    terminal.clear()?;
    Ok(())
}
