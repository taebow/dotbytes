//! Terminal set-up, and the reports that the terminal sends about its size and the mouse.

use std::io::{self, Read, stdin};
use std::process::Command;
use std::sync::mpsc::{Receiver, channel};
use std::thread;

/// Hide the cursor, report mouse movements (1003, 1006) and size changes (2048, which also reports the current size).
pub const START: &str = "\x1b[?25l\x1b[?1003h\x1b[?1006h\x1b[?2048h";

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Report {
    Size { columns: usize, rows: usize },
    Mouse { column: usize, row: usize },
}

/// Makes the terminal send reports at once instead of after a new line, and without showing them.
///
/// # Errors
/// When `stty` is missing or the input is not a terminal.
pub fn read_without_echo() -> io::Result<()> {
    let status = Command::new("stty").args(["-icanon", "-echo"]).status()?;
    if status.success() {
        Ok(())
    } else {
        Err(io::Error::other("the input is not a terminal"))
    }
}

/// Reads the reports in the background. The channel closes with the terminal.
pub fn reports() -> Receiver<Report> {
    let (sender, receiver) = channel();
    thread::spawn(move || {
        let mut unread = Vec::new();
        let mut buffer = [0; 4096];
        while let Ok(length @ 1..) = stdin().read(&mut buffer) {
            unread.extend_from_slice(&buffer[..length]);
            for report in take_reports(&mut unread) {
                if sender.send(report).is_err() {
                    return;
                }
            }
        }
    });
    receiver
}

/// Takes the complete reports out of `unread`, and leaves a report whose end has not arrived yet.
fn take_reports(unread: &mut Vec<u8>) -> Vec<Report> {
    let mut reports = Vec::new();
    let mut read = 0;
    while let Some(start) =
        position(&unread[read..], |byte| byte == b'\x1b').map(|offset| read + offset)
    {
        // After ESC and [, a report ends with its first letter
        let Some(end) = position(&unread[start + 1..], |byte| byte.is_ascii_alphabetic()) else {
            unread.drain(..start);
            return reports;
        };
        let end = start + 1 + end;
        reports.extend(parse_report(&unread[start..=end]));
        read = end + 1;
    }
    unread.clear();
    reports
}

fn position(bytes: &[u8], is_match: impl Fn(u8) -> bool) -> Option<usize> {
    bytes.iter().position(|&byte| is_match(byte))
}

fn parse_report(bytes: &[u8]) -> Option<Report> {
    let text = str::from_utf8(bytes).ok()?.strip_prefix("\x1b[")?;
    if let Some(mouse) = text.strip_prefix('<') {
        let mut numbers = mouse
            .trim_end_matches(['M', 'm'])
            .split(';')
            .skip(1)
            .map(str::parse::<usize>);
        let (column, row) = (numbers.next()?.ok()?, numbers.next()?.ok()?);
        return Some(Report::Mouse {
            column: column.checked_sub(1)?,
            row: row.checked_sub(1)?,
        });
    }
    let mut numbers = text
        .strip_prefix("48;")?
        .strip_suffix('t')?
        .split(';')
        .map(str::parse);
    let (rows, columns) = (numbers.next()?.ok()?, numbers.next()?.ok()?);
    Some(Report::Size { columns, rows })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_size_and_mouse_reports() {
        let mut unread = b"\x1b[48;50;160;900;1600t\x1b[<35;80;25M".to_vec();

        let reports = take_reports(&mut unread);

        assert_eq!(
            reports,
            [
                Report::Size {
                    columns: 160,
                    rows: 50
                },
                Report::Mouse {
                    column: 79,
                    row: 24
                }
            ]
        );
        assert!(unread.is_empty());
    }

    #[test]
    fn keeps_a_report_that_arrives_in_two_parts() {
        let mut unread = b"\x1b[<35;8".to_vec();
        assert_eq!(take_reports(&mut unread), []);

        unread.extend_from_slice(b"0;25M");
        assert_eq!(
            take_reports(&mut unread),
            [Report::Mouse {
                column: 79,
                row: 24
            }]
        );
    }

    #[test]
    fn ignores_unknown_input() {
        let mut unread = b"abc\x1b[A\x1b[<35;0;0M".to_vec();
        assert_eq!(take_reports(&mut unread), []);
    }
}
