//! Colours of the characters.

/// Colours from still water to the top of a wave: the Neon HUD palette.
const GRADIENT: [(f32, [f32; 3]); 4] = [
    (0.0, [42.0, 40.0, 66.0]),
    (0.35, [95.0, 91.0, 130.0]),
    (0.7, [168.0, 155.0, 240.0]),
    (1.0, [127.0, 212.0, 230.0]),
];
/// Colour for a light from 0 to 1.
pub fn colour(light: f32) -> [u8; 3] {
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

    #[test]
    fn colours_go_from_the_darkest_to_the_brightest_stop() {
        assert_eq!(colour(0.0), [42, 40, 66]);
        assert_eq!(colour(1.0), [127, 212, 230]);
    }
}
