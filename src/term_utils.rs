use std::io::{Result, stdout};

use crossterm::{
    cursor,
    ExecutableCommand,
    event::{Event as TermEvent, KeyCode::{self, Char}, KeyEvent, KeyModifiers, read},
    terminal::{disable_raw_mode, enable_raw_mode}
};

pub fn init() -> Result<()>{
    enable_raw_mode()?;
    stdout().execute(cursor::Hide)?;
    Ok(())
}

pub fn teardown() -> Result<()> {
    disable_raw_mode()?;
    Ok(())
}

#[derive(Debug)]
pub enum EventArrow {
    UP,
    DOWN,
    LEFT,
    RIGHT
}

#[derive(Debug)]
pub enum Event {
    Quit,
    Escape,
    Char(char),
    Enter,
    Backspace,
    Arrow(EventArrow),
    Unknown,
    Noop
}

pub fn read_event() -> Result<Event> {
    Ok(match read()? {
        TermEvent::Key(KeyEvent { code, modifiers, kind, state }) => {
            match code {
                Char('q') if modifiers == KeyModifiers::CONTROL => {
                    Event::Quit
                }
                Char(c) => Event::Char(c),
                KeyCode::Esc => Event::Escape,
                KeyCode::Enter => Event::Enter,
                KeyCode::Backspace => Event::Backspace,
                KeyCode::Up => Event::Arrow(EventArrow::UP),
                KeyCode::Down => Event::Arrow(EventArrow::DOWN),
                KeyCode::Left => Event::Arrow(EventArrow::LEFT),
                KeyCode::Right => Event::Arrow(EventArrow::RIGHT),
                _ => Event::Noop
            }
        }
        _ => Event::Noop
    })
}