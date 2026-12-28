//! Picture that tells the graphics card what to draw. It is not made to be looked at.
//!
//! Each cell of the screen is two pixels:
//! 1. index of the glyph plus one (0: empty cell), then the place inside the cell, from left and from top;
//! 2. colour.

use crate::glyph::colour;
use crate::swarm::Character;

const BYTES_PER_CELL: usize = 6;
/// The place inside a cell, from 0 to 1, as a byte.
const PLACE_STEPS: f32 = 256.0;

pub struct Picture {
    columns: usize,
    rows: usize,
    /// File header, then the pixels.
    file: Vec<u8>,
    header_length: usize,
    lights: Vec<f32>,
}

impl Picture {
    pub fn new(columns: usize, rows: usize) -> Self {
        // PPM: the simplest picture format, with three bytes for each pixel
        let mut file = format!("P6 {} {rows} 255\n", columns * 2).into_bytes();
        let header_length = file.len();
        file.resize(header_length + columns * rows * BYTES_PER_CELL, 0);
        Self {
            columns,
            rows,
            file,
            header_length,
            lights: vec![0.0; columns * rows],
        }
    }

    pub fn clear(&mut self) {
        self.file[self.header_length..].fill(0);
        self.lights.fill(0.0);
    }

    /// Where two characters start in the same cell, the brighter one stays.
    pub fn draw(&mut self, character: &Character) {
        let (column, row) = (character.column.floor(), character.row.floor());
        if column < 0.0 || row < 0.0 || column >= self.columns as f32 || row >= self.rows as f32 {
            return;
        }
        let cell = row as usize * self.columns + column as usize;
        if self.lights[cell] >= character.light {
            return;
        }
        self.lights[cell] = character.light;
        let [red, green, blue] = colour(character.light);
        let start = self.header_length + cell * BYTES_PER_CELL;
        self.file[start..start + BYTES_PER_CELL].copy_from_slice(&[
            // The alphabet is far smaller than a byte: a test checks it
            (character.glyph.index + 1) as u8,
            ((character.column - column) * PLACE_STEPS) as u8,
            ((character.row - row) * PLACE_STEPS) as u8,
            red,
            green,
            blue,
        ]);
    }

    pub fn file(&self) -> &[u8] {
        &self.file
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::glyph::Glyph;
    use crate::swarm::alphabet;

    fn character(column: f32, row: f32, index: usize, light: f32) -> Character {
        Character {
            column,
            row,
            glyph: Glyph {
                index,
                character: '+',
                is_wide: false,
            },
            light,
        }
    }

    #[test]
    fn every_glyph_fits_in_a_byte() {
        assert!(alphabet().chars().count() < usize::from(u8::MAX));
    }

    #[test]
    fn cell_holds_glyph_place_and_colour() {
        let mut picture = Picture::new(3, 2);
        picture.draw(&character(1.5, 1.25, 6, 1.0));

        assert!(picture.file().starts_with(b"P6 6 2 255\n"));
        let cell = &picture.file()[b"P6 6 2 255\n".len() + 4 * BYTES_PER_CELL..][..BYTES_PER_CELL];
        assert_eq!(cell, [7, 128, 64, 127, 212, 230]);
    }

    #[test]
    fn brighter_character_stays_and_outside_is_ignored() {
        let mut picture = Picture::new(1, 1);
        picture.draw(&character(0.0, 0.0, 1, 0.9));
        picture.draw(&character(0.0, 0.0, 2, 0.2));
        picture.draw(&character(-0.5, 0.0, 3, 1.0));
        picture.draw(&character(1.0, 0.0, 4, 1.0));

        assert_eq!(picture.file[picture.header_length], 2);
    }
}
