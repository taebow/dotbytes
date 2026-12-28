//! Background of the login screen and of the lock screen: a swarm of characters on a water surface.
//!
//! Waves cross it now and then, and at each key. The mouse makes smaller ones. This program computes the swarm and
//! makes pictures of it; Quickshell draws them (Swarm.qml), and asks for each one, so that nothing is computed while
//! the screen is off.
//!
//! Usage: `login-background FOLDER [KEY_LOG]`. The pictures go to FOLDER. KEY_LOG is the file with the output of the
//! login box, where the program counts the keys.
//!
//! First writes `alphabet CHARACTERS`. Then reads one request on each line:
//! - `size COLUMNS ROWS`: starts a new swarm;
//! - `mouse COLUMN ROW`: the mouse has moved. Both numbers can have decimals;
//! - `key`: a key was pressed. The lock screen never says which one;
//! - `picture`: writes the path of the next picture.

mod colour;
mod key_log;
mod picture;
mod random;
mod swarm;

use std::env;
use std::error::Error;
use std::fs;
use std::io::{Write, stdin, stdout};
use std::path::PathBuf;
use std::time::{Duration, Instant};

use key_log::KeyLog;
use picture::Picture;
use random::Random;
use swarm::{Swarm, alphabet};

/// After a pause, the swarm continues where it was instead of jumping.
const LONGEST_STEP: Duration = Duration::from_millis(100);

#[derive(PartialEq, Debug)]
enum Request {
    Size { columns: usize, rows: usize },
    Mouse { column: f32, row: f32 },
    Key,
    Picture,
}

fn main() -> Result<(), Box<dyn Error>> {
    let mut arguments = env::args_os().skip(1).map(PathBuf::from);
    let folder = arguments
        .next()
        .ok_or("usage: login-background FOLDER [KEY_LOG]")?;
    let mut key_log = arguments
        .next()
        .map(|path| KeyLog::open(&path))
        .transpose()?;
    fs::create_dir_all(&folder)?;
    // Two files, so that the lock screen never reads the one that is being written
    let files: [PathBuf; 2] = ["0.ppm", "1.ppm"].map(|name| folder.join(name));
    let mut next_file = 0;
    let mut water: Option<(Picture, Swarm)> = None;
    let mut last_step = Instant::now();

    writeln!(stdout(), "alphabet {}", alphabet())?;
    for line in stdin().lines() {
        let line = line?;
        let request = parse_request(&line).ok_or_else(|| format!("unknown request: {line}"))?;
        if let Request::Size { columns, rows } = request {
            water = Some((
                Picture::new(columns, rows),
                Swarm::new(columns, rows, Random::from_system()),
            ));
            continue;
        }
        let Some((picture, swarm)) = &mut water else {
            continue;
        };
        match request {
            Request::Mouse { column, row } => swarm.move_mouse(column, row),
            Request::Key => swarm.start_edge_wave(),
            Request::Picture => {
                for _ in 0..key_log.as_mut().map_or(Ok(0), KeyLog::count_new_keys)? {
                    swarm.start_edge_wave();
                }
                swarm.step(last_step.elapsed().min(LONGEST_STEP).as_secs_f32());
                last_step = Instant::now();
                picture.clear();
                for character in swarm.characters() {
                    picture.draw(&character);
                }
                let file = &files[next_file];
                next_file = 1 - next_file;
                fs::write(file, picture.file())?;
                writeln!(stdout(), "{}", file.display())?;
            }
            Request::Size { .. } => {}
        }
    }
    Ok(())
}

fn parse_request(line: &str) -> Option<Request> {
    let words: Vec<&str> = line.split(' ').collect();
    match words.as_slice() {
        ["size", columns, rows] => Some(Request::Size {
            columns: columns.parse().ok()?,
            rows: rows.parse().ok()?,
        }),
        ["mouse", column, row] => Some(Request::Mouse {
            column: column.parse().ok()?,
            row: row.parse().ok()?,
        }),
        ["key"] => Some(Request::Key),
        ["picture"] => Some(Request::Picture),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_every_request() {
        assert_eq!(
            parse_request("size 240 75"),
            Some(Request::Size {
                columns: 240,
                rows: 75
            })
        );
        assert_eq!(
            parse_request("mouse 12.5 7"),
            Some(Request::Mouse {
                column: 12.5,
                row: 7.0
            })
        );
        assert_eq!(parse_request("key"), Some(Request::Key));
        assert_eq!(parse_request("picture"), Some(Request::Picture));
        assert_eq!(parse_request("size 240"), None);
        assert_eq!(parse_request("key a"), None);
    }
}
