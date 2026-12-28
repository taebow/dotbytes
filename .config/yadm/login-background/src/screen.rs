//! Grid of characters that sends only the changed cells to the terminal.

use std::fmt::Write;

/// Colours from still water to the top of a wave: the Neon HUD palette.
const GRADIENT: [(f32, [f32; 3]); 4] = [
    (0.0, [42.0, 40.0, 66.0]),
    (0.35, [95.0, 91.0, 130.0]),
    (0.7, [168.0, 155.0, 240.0]),
    (1.0, [127.0, 212.0, 230.0]),
];
/// Few steps, so that a small change of light does not redraw the cell.
const SHADES: u8 = 32;

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Glyph {
    pub character: char,
    /// Korean and Chinese characters take two cells.
    pub is_wide: bool,
}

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

    /// Puts a glyph on the grid. `light` goes from 0 to 1; where two glyphs meet, the brighter one stays.
    pub fn put(&mut self, column: usize, row: usize, glyph: Glyph, light: f32) {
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

fn colour(light: f32) -> [u8; 3] {
    let end = GRADIENT
        .iter()
        .position(|&(stop, _)| light <= stop)
        .unwrap_or(GRADIENT.len() - 1)
        .max(1);
    let ((from, dark), (to, bright)) = (GRADIENT[end - 1], GRADIENT[end]);
    let share = (light - from) / (to - from);
    std::array::from_fn(|channel| (dark[channel] + (bright[channel] - dark[channel]) * share) as u8)
}

#[cfg(test)]
mod tests {
    use super::*;

    const NARROW: Glyph = Glyph {
        character: '+',
        is_wide: false,
    };
    const WIDE: Glyph = Glyph {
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

    #[test]
    fn colours_go_from_the_darkest_to_the_brightest_stop() {
        assert_eq!(colour(0.0), [42, 40, 66]);
        assert_eq!(colour(1.0), [127, 212, 230]);
    }
}
