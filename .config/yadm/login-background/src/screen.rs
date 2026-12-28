//! Grid of characters that sends only the changed cells to the terminal.

use std::fmt::Write;

use crate::glyph::{Glyph, colour};
use crate::swarm::Character;

/// Few steps, so that a small change of light does not redraw the cell.
const SHADES: u8 = 32;

#[derive(Clone, Copy, PartialEq, Debug)]
enum Cell {
    Empty,
    Glyph {
        glyph: Glyph,
        shade: u8,
    },
    /// Second half of the wide character on the left.
    WideEnd,
}

pub struct Screen {
    columns: usize,
    cells: Vec<Cell>,
    shown: Vec<Cell>,
}

impl Screen {
    pub fn new(columns: usize, rows: usize) -> Self {
        let cells = vec![Cell::Empty; columns * rows];
        Self {
            columns,
            shown: cells.clone(),
            cells,
        }
    }

    pub fn clear(&mut self) {
        self.cells.fill(Cell::Empty);
    }

    /// Puts a character in the cell where it is.
    pub fn draw(&mut self, character: &Character) {
        if character.column >= 0.0 && character.row >= 0.0 {
            let (column, row) = (character.column as usize, character.row as usize);
            self.put(column, row, character.glyph, character.light);
        }
    }

    /// Puts a glyph on the grid. `light` goes from 0 to 1; where two glyphs meet, the brighter one stays.
    fn put(&mut self, column: usize, row: usize, glyph: Glyph, light: f32) {
        let width = if glyph.is_wide { 2 } else { 1 };
        if column + width > self.columns || (row + 1) * self.columns > self.cells.len() {
            return;
        }
        let shade = (light.clamp(0.0, 1.0) * f32::from(SHADES)) as u8;
        let start = row * self.columns + column;
        if (start..start + width)
            .any(|index| self.shade_at(index).is_some_and(|other| other >= shade))
        {
            return;
        }
        for index in start..start + width {
            self.remove(index);
        }
        self.cells[start] = Cell::Glyph { glyph, shade };
        if glyph.is_wide {
            self.cells[start + 1] = Cell::WideEnd;
        }
    }

    fn shade_at(&self, index: usize) -> Option<u8> {
        match self.cells[index] {
            Cell::Empty => None,
            Cell::Glyph { shade, .. } => Some(shade),
            Cell::WideEnd => self.shade_at(index - 1),
        }
    }

    /// Empties a cell, and the other half of a wide character.
    fn remove(&mut self, index: usize) {
        match self.cells[index] {
            Cell::Glyph { glyph, .. } if glyph.is_wide => self.cells[index + 1] = Cell::Empty,
            Cell::WideEnd => self.cells[index - 1] = Cell::Empty,
            Cell::Glyph { .. } | Cell::Empty => {}
        }
        self.cells[index] = Cell::Empty;
    }

    /// Writes the terminal codes that turn the shown picture into the new one.
    pub fn write_changes(&mut self, output: &mut String) {
        for (index, (cell, shown)) in self.cells.iter().zip(&self.shown).enumerate() {
            if cell == shown {
                continue;
            }
            let (row, column) = (index / self.columns + 1, index % self.columns + 1);
            // Writing to a String cannot fail
            let _ = match *cell {
                Cell::Empty => write!(output, "\x1b[{row};{column}H "),
                Cell::Glyph { glyph, shade } => {
                    let [red, green, blue] = colour(f32::from(shade) / f32::from(SHADES));
                    write!(
                        output,
                        "\x1b[{row};{column}H\x1b[38;2;{red};{green};{blue}m{}",
                        glyph.character
                    )
                }
                // Written together with its first half
                Cell::WideEnd => Ok(()),
            };
        }
        self.shown.copy_from_slice(&self.cells);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const NARROW: Glyph = Glyph {
        index: 0,
        character: '+',
        is_wide: false,
    };
    const WIDE: Glyph = Glyph {
        index: 1,
        character: '水',
        is_wide: true,
    };

    fn changes(screen: &mut Screen) -> String {
        let mut output = String::new();
        screen.write_changes(&mut output);
        output
    }

    #[test]
    fn unchanged_picture_writes_nothing() {
        let mut screen = Screen::new(10, 2);
        screen.put(3, 1, NARROW, 0.5);
        assert!(changes(&mut screen).contains("\x1b[2;4H"));

        screen.clear();
        screen.put(3, 1, NARROW, 0.5);
        assert_eq!(changes(&mut screen), "");
    }

    #[test]
    fn brighter_glyph_replaces_both_halves_of_a_wide_one() {
        let mut screen = Screen::new(4, 1);
        screen.put(0, 0, WIDE, 0.2);
        screen.put(1, 0, NARROW, 0.9);

        assert_eq!(screen.cells[0], Cell::Empty);
        assert!(matches!(screen.cells[1], Cell::Glyph { glyph: NARROW, .. }));
    }

    #[test]
    fn darker_glyph_does_not_replace_a_brighter_one() {
        let mut screen = Screen::new(4, 1);
        screen.put(0, 0, WIDE, 0.9);
        screen.put(1, 0, NARROW, 0.2);

        assert_eq!(screen.cells[1], Cell::WideEnd);
    }

    #[test]
    fn glyph_outside_the_grid_is_ignored() {
        let mut screen = Screen::new(4, 1);
        screen.put(3, 0, WIDE, 0.9);
        screen.put(0, 1, NARROW, 0.9);

        assert_eq!(changes(&mut screen), "");
    }
}
