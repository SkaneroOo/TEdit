use std::{fs::File, io::{Write, stdout}, path::Path};

use crossterm::{ExecutableCommand, cursor, terminal};

use crate::llist::LList;

#[derive(PartialEq)]
pub enum TeditMode {
    Normal,
    Command,
    Insert,
}

pub struct State {
    pub files: Vec<LList>,
    pub size: (u16, u16),
    pub window_offsets: Vec<(u16, u16)>,
    pub command: String,
    pub focused_ids: usize,
    pub mode: TeditMode
}

impl State {
    pub fn new() -> Self {
        Self {
            files: vec![],
            size: terminal::size().expect("Cannot read size of the terminal"),
            window_offsets: vec![],
            command: "".to_string(),
            focused_ids: 0,
            mode: TeditMode::Normal
        }
    }

    pub fn open_file(&mut self) {
        let path = Path::new(&self.command);
        let file = if !path.exists() {
            File::create_new(path).expect("Cannot create specified file")
        } else {
            File::options().write(true).read(true).open(path).expect("Cannot open file for writing")
        };
        let llist = LList::from_file(file).expect("Unexpected error occured. Cannot parse file");
        self.command.clear();
        self.files.push(llist);
        self.window_offsets.push((0, 0));
        self.focused_ids = self.files.len() - 1;
        self.show_cursor();
        self.update_cursor();
    }

    pub fn show_cursor(&self) {
        let _ = stdout().execute(cursor::Show);
    }

    pub fn command_cursor(&self) {
        let _ = stdout().execute(cursor::Show).and_then(|s|
            s.execute(cursor::MoveTo(3, self.size.1))
        );
    }

    pub fn move_cursor_left(&self, n: u16) {
        let _ = stdout().execute(cursor::MoveLeft(n));
    }

    pub fn move_cursor_right(&self, n: u16) {
        let _ = stdout().execute(cursor::MoveRight(n));
    }

    pub fn hide_cursor(&self) {
        let _ = stdout().execute(cursor::Hide);
    }

    pub fn update_cursor(&self) {
        let mut position = self.files[self.focused_ids].cursor;
        let (x_off, y_off) = self.window_offsets[self.focused_ids];
        let bar_width = self.files[self.focused_ids].size.to_string().len() as u16;
        position.x += bar_width + 3;
        position.x -= x_off;
        position.y -= y_off;
        let _ = stdout().execute(cursor::MoveTo(position.x, position.y));
    }

    pub fn display(&self) {
        let cursor_start_position = cursor::position().unwrap();
        let _ = stdout().execute(terminal::Clear(terminal::ClearType::All)).unwrap().execute(cursor::MoveTo(0, 0));
        if self.files.is_empty() {
            self.print_empty();
            let _ = stdout().execute(cursor::MoveTo(cursor_start_position.0, cursor_start_position.1));
            return;
        }
        let bar_width = self.files[self.focused_ids].size.to_string().len();
        let start_line = self.files[self.focused_ids].cursor.y;
        let back_by = start_line - self.window_offsets[self.focused_ids].1;
        let mut line = match self.files[self.focused_ids].current.clone() {
            Some(l) => l,
            None => {
                self.print_empty();
                let _ = stdout().execute(cursor::MoveTo(cursor_start_position.0, cursor_start_position.1));
                return;
            }
        };
        for _ in 0..back_by {
            let prev = line.borrow().prev.clone();
            match prev {
                Some(p) => line = p,
                None => break
            }
        }
        let mut current_line = Some(line);
        for i in 1..self.size.1 - 1 {
            if let Some(line) = current_line {
                print!(" {:>bar_width$} |{:text_width$}|\r\n", i, line.borrow().value, text_width = self.size.0 as usize - bar_width - 4);
                current_line = line.borrow().next.clone();
            } else {
                self.print_empty_line(bar_width);
            }
        }
        print!(" {} |{}|\r\n", " ".repeat(bar_width),  "-".repeat(self.size.0 as usize - 4 - bar_width));
        print!(" > {}{}\r", self.command, " ".repeat(self.size.0 as usize - 3 - self.command.len()));
        let _ = stdout().execute(cursor::MoveTo(cursor_start_position.0, cursor_start_position.1));
    }

    fn print_empty(&self) {
        for _ in 0..self.size.1 - 2 {
            self.print_empty_line(1);
        }
        print!("   |{}|\r\n", "-".repeat(self.size.0 as usize - 5));
        print!(" > {}{}\r", self.command, " ".repeat(self.size.0 as usize - 3 - self.command.len()));
        let _ = stdout().flush();
    }

    fn print_empty_line(&self, bar_width: usize) {
        print!(" {}~ |{}|\r\n", " ".repeat(bar_width - 1), " ".repeat(self.size.0 as usize - bar_width - 4))
    }
}