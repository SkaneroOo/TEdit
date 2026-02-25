use std::{env, fs::File, io::{self, BufWriter, Read, Write}};
use crossterm::terminal::{self, enable_raw_mode, disable_raw_mode};
use tedit::{display::{State, TeditMode}, llist::LList, term_utils::{Event, init, read_event, teardown}};

fn sym_dbg<T: Into<char> + std::fmt::Display + std::fmt::UpperHex + Copy>(sym: T) {
    let c: char = sym.into();
    print!("0x{0:X}: {0:03}", sym);
    if !c.is_control() {
        print!(" {}", c);
    }
    print!("\r\n");
}

fn main() -> io::Result<()> {
    // let args: Vec<String> = env::args().into_iter().skip(1).collect();

    // let file = if args.len() != 0 {
    //     Some(args[0].clone())
    // } else { None };

    // let file = File::open(file.unwrap()).unwrap();
    // let mut list = LList::from_file(file).unwrap();
    // list.move_down(5);
    // list.move_up(2);
    // list.move_down(13);
    // list.move_up(200);
    // list.move_down(200);
    // list.dbg();

    let logfile = File::options().write(true).create(true).open("log.txt").unwrap();
    let mut log_writer = BufWriter::new(logfile);

    init()?;

    let mut state = State::new();

    loop {
        state.display();
        let event = read_event().expect("Unexpected error occured");
        log_writer.write_fmt(format_args!("Received event: {:?}\n", event)).unwrap();
        match event {
            Event::Quit => {break}
            Event::Noop => {}
            Event::Unknown => { panic!("Unexpected event") },
            Event::Escape => {
                match state.mode {
                    TeditMode::Normal => {
                        state.mode = TeditMode::Command;
                        state.command_cursor();
                        log_writer.write(b"TeditMode::Normal -> TeditMode::Command\n").unwrap();
                    }
                    TeditMode::Command => {
                        state.command.clear();
                        state.mode = TeditMode::Normal;
                        if state.files.is_empty() {
                            state.hide_cursor();
                        }
                        log_writer.write(b"TeditMode::Command -> TeditMode::Normal\n").unwrap();
                    }
                    TeditMode::Insert => {
                        state.mode = TeditMode::Normal;
                        log_writer.write(b"TeditMode::Normal -> TeditMode::Command\n").unwrap();
                    }
                }
            }
            Event::Char(c) => {
                if state.mode == TeditMode::Command {
                    state.command.push(c);
                    state.move_cursor_right(1);
                    log_writer.write_fmt(format_args!("Written to command: {}\n", c)).unwrap();
                }
            }
            Event::Backspace => {
                if state.mode == TeditMode::Command {
                    state.command.pop();
                    state.move_cursor_left(1);
                }
            }
            Event::Enter => {
                if state.mode == TeditMode::Command {
                    log_writer.write_fmt(format_args!("Openning file: {}\n", state.command)).unwrap();
                    state.open_file();
                    state.mode = TeditMode::Normal;
                }
            }
            _ => unimplemented!()
        }
    }

    log_writer.flush().unwrap();
    teardown()
}
