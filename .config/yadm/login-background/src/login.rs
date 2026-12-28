//! Draws the swarm in the terminal, behind the login box.

use std::error::Error;
use std::io::{Write, stdout};
use std::path::Path;
use std::sync::mpsc::TryRecvError;
use std::thread;
use std::time::{Duration, Instant};

use crate::key_log::KeyLog;
use crate::random::Random;
use crate::screen::Screen;
use crate::swarm::Swarm;
use crate::terminal::{self, Report};

const FRAME: Duration = Duration::from_millis(33);
/// After a pause of the laptop, the swarm continues where it was instead of jumping.
const LONGEST_STEP: Duration = Duration::from_millis(100);

/// # Errors
/// When the terminal or the key log cannot be used.
pub fn run(key_log: &Path) -> Result<(), Box<dyn Error>> {
    let mut key_log = KeyLog::open(key_log)?;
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
                        swarm.move_mouse(column as f32, row as f32);
                    }
                }
                Err(TryRecvError::Empty) => break,
                Err(TryRecvError::Disconnected) => return Ok(()),
            }
        }
        let new_keys = key_log.count_new_keys()?;
        if let Some((screen, swarm)) = &mut water {
            for _ in 0..new_keys {
                swarm.start_edge_wave();
            }
            swarm.step((frame_start - last_step).min(LONGEST_STEP).as_secs_f32());
            last_step = frame_start;
            screen.clear();
            for character in swarm.characters() {
                screen.draw(&character);
            }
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
