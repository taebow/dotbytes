//! Background of the login screen: a swarm of characters on a water surface.
//!
//! Waves cross it now and then, and at each key that the login box shows. The mouse makes smaller ones.
//! Usage: `login-background [KEY_LOG]`, where KEY_LOG is the file with the output of the login box.

mod key_log;
mod random;
mod screen;
mod swarm;
mod terminal;

use std::env;
use std::error::Error;
use std::io::{Write, stdout};
use std::path::Path;
use std::sync::mpsc::TryRecvError;
use std::thread;
use std::time::{Duration, Instant};

use key_log::KeyLog;
use random::Random;
use screen::Screen;
use swarm::Swarm;
use terminal::Report;

const FRAME: Duration = Duration::from_millis(33);
/// After a pause of the laptop, the swarm continues where it was instead of jumping.
const LONGEST_STEP: Duration = Duration::from_millis(100);

fn main() -> Result<(), Box<dyn Error>> {
    let mut key_log = env::args_os()
        .nth(1)
        .map(|path| KeyLog::open(Path::new(&path)))
        .transpose()?;
    terminal::read_without_echo()?;
    let reports = terminal::reports();
    let mut output = String::from(terminal::START);
    let mut water: Option<(Screen, Swarm)> = None;
    let mut last_step = Instant::now();

    loop {
        let frame_start = Instant::now();
        loop {
            match reports.try_recv() {
                Ok(Report::Size { columns, rows }) => {
                    output.push_str("\x1b[2J");
                    water = Some((
                        Screen::new(columns, rows),
                        Swarm::new(columns, rows, Random::from_system()),
                    ));
                }
                Ok(Report::Mouse { column, row }) => {
                    if let Some((_, swarm)) = &mut water {
                        swarm.move_mouse(column, row);
                    }
                }
                Err(TryRecvError::Empty) => break,
                Err(TryRecvError::Disconnected) => return Ok(()),
            }
        }
        let new_keys = key_log.as_mut().map_or(Ok(0), KeyLog::count_new_keys)?;
        if let Some((screen, swarm)) = &mut water {
            for _ in 0..new_keys {
                swarm.start_edge_wave();
            }
            swarm.step((frame_start - last_step).min(LONGEST_STEP).as_secs_f32());
            last_step = frame_start;
            screen.clear();
            swarm.draw(screen);
            // Between these two codes the terminal waits, so it never shows half a picture
            output.push_str("\x1b[?2026h");
            screen.write_changes(&mut output);
            output.push_str("\x1b[?2026l");
        }
        stdout().write_all(output.as_bytes())?;
        stdout().flush()?;
        output.clear();
        thread::sleep(FRAME.saturating_sub(frame_start.elapsed()));
    }
}
