//! Counts key presses from what the login box prints, so that this program never receives the password.
//!
//! `script` appends the output of tuigreet to a file: one star for each character of the password.

use std::fs::{File, OpenOptions};
use std::io::{self, Read, Seek};
use std::path::Path;

/// More characters than this at once is a redraw of the box, not typing.
const MOST_KEYS_AT_ONCE: usize = 4;
/// The box prints without end, so the file is emptied now and then. `script` appends, so it continues at the start.
const LARGEST_FILE: u64 = 64 * 1024;

pub struct KeyLog {
    file: File,
    escape: Escape,
}

/// Position inside a terminal code, which can arrive in two parts.
#[derive(Clone, Copy, PartialEq)]
enum Escape {
    Outside,
    Started,
    Inside,
}

impl KeyLog {
    /// # Errors
    /// When the file cannot be created.
    pub fn open(path: &Path) -> io::Result<Self> {
        let file = OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(true)
            .open(path)?;
        Ok(Self {
            file,
            escape: Escape::Outside,
        })
    }

    /// Number of keys pressed since the last call.
    ///
    /// # Errors
    /// When the file cannot be read.
    pub fn count_new_keys(&mut self) -> io::Result<usize> {
        // Another screen has emptied the file
        if self.file.metadata()?.len() < self.file.stream_position()? {
            self.file.rewind()?;
        }
        let mut output = Vec::new();
        self.file.read_to_end(&mut output)?;
        if self.file.stream_position()? > LARGEST_FILE {
            self.file.set_len(0)?;
            self.file.rewind()?;
        }
        Ok(count_keys(&mut self.escape, &output))
    }
}

fn count_keys(escape: &mut Escape, output: &[u8]) -> usize {
    let printed: Vec<u8> = output
        .iter()
        .copied()
        .filter(|&byte| is_printed(escape, byte))
        .collect();
    // Only the clock prints digits
    let is_clock = printed
        .iter()
        .any(|&byte| byte.is_ascii_digit() || byte == b':');
    if is_clock || printed.len() > MOST_KEYS_AT_ONCE {
        0
    } else {
        printed.len()
    }
}

fn is_printed(escape: &mut Escape, byte: u8) -> bool {
    let (next, is_printed) = match (*escape, byte) {
        (_, b'\x1b') => (Escape::Started, false),
        (Escape::Started, b'[') => (Escape::Inside, false),
        (Escape::Inside, b'@'..=b'~') | (Escape::Started, _) => (Escape::Outside, false),
        (Escape::Inside, _) => (Escape::Inside, false),
        (Escape::Outside, _) => (Escape::Outside, !byte.is_ascii_control()),
    };
    *escape = next;
    is_printed
}

#[cfg(test)]
mod tests {
    use super::*;

    fn count(output: &[u8]) -> usize {
        count_keys(&mut Escape::Outside, output)
    }

    #[test]
    fn counts_stars_and_deleted_stars() {
        assert_eq!(count(b"\x1b[9;30H\x1b[1m*\x1b[?25h"), 1);
        assert_eq!(count(b"\x1b[9;30H***\x1b[?25h"), 3);
        assert_eq!(count(b"\x1b[9;30H \x1b[?25h"), 1);
    }

    #[test]
    fn ignores_the_clock_and_a_full_redraw() {
        assert_eq!(count(b"\x1b[1;40H7\x1b[?25h"), 0);
        assert_eq!(count(b"\x1b[5;9HAuthenticate into"), 0);
        assert_eq!(count(b"\x1b[?25l\x1b[?25h"), 0);
    }

    #[test]
    fn follows_a_code_after_the_clock() {
        let mut escape = Escape::Outside;
        assert_eq!(count_keys(&mut escape, b"\x1b[1;40H7\x1b[9"), 0);
        assert_eq!(count_keys(&mut escape, b";30H*"), 1);
    }

    #[test]
    fn follows_a_code_that_arrives_in_two_parts() {
        let mut escape = Escape::Outside;
        assert_eq!(count_keys(&mut escape, b"\x1b[9"), 0);
        assert_eq!(count_keys(&mut escape, b";30H*"), 1);
    }

    #[test]
    fn two_screens_can_read_the_same_file() {
        let path = std::env::temp_dir().join(format!("key-log-test-{}", std::process::id()));
        let mut first = KeyLog::open(&path).unwrap();
        std::fs::write(&path, "\x1b[9;30H**").unwrap();
        assert_eq!(first.count_new_keys().unwrap(), 2);

        let mut second = KeyLog::open(&path).unwrap();
        std::fs::write(&path, "*").unwrap();
        assert_eq!(first.count_new_keys().unwrap(), 1);
        assert_eq!(second.count_new_keys().unwrap(), 1);
        std::fs::remove_file(&path).unwrap();
    }
}
