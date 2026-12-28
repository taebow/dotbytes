//! Characters that float on a water surface, carried by waves from the edges of the screen and from the mouse.
//!
//! Lengths are in columns. A row is as high as two columns are wide, so that waves are round.

use std::f32::consts::{PI, TAU};
use std::ops::Range;

use crate::glyph::Glyph;
use crate::random::Random;

const ROW_HEIGHT: f32 = 2.0;

/// Cells of the screen for each character of the swarm.
const CELLS_PER_PARTICLE: usize = 7;
/// One symbol of each shape: two that look alike at this size, such as ♣ and ☘, would waste a place. All of them
/// take one cell, which excludes the symbols that terminals show as emoji, such as ⚓.
const SYMBOLS: &[char] = &[
    'λ', 'Σ', 'Ω', 'π', 'ψ', '∞', '∫', '√', '≈', '∀', '∴', '§', '¶', '&', '@', '#', '%', '?', '†',
    '{', '€', '¥', '→', '↻', '⇄', '↯', '↵', '⌘', '⌂', '⏻', '◆', '□', '▲', '★', '☾', '▞', '⣿', '♪',
    '♠', '♥', '☼', '☯', '☠', '⚑', '♞', '♛', '✓', '✂', '☂', '✈', '4', '7', 'Ж', 'Ю', '×', '·',
];
/// Dream, sun, star, river, forest, dragon.
const KOREAN: &[char] = &['꿈', '해', '별', '강', '숲', '용'];
/// Water, gate, dream, mountain.
const CHINESE: &[char] = &['水', '門', '夢', '山'];
const KOREAN_SHARE: f32 = 0.14;
const CHINESE_SHARE: f32 = 0.03;
/// Chance that a character changes into another one, per second.
const CHANGES_PER_SECOND: f32 = 0.04;

/// Light of a character on still water, from the deepest to the nearest.
const STILL_LIGHT: Range<f32> = 0.05..0.5;
/// Each character floats in its own direction, at its own speed in columns per second.
const FLOAT_SPEED: Range<f32> = 0.4..4.0;
/// Small swell that makes the still water shimmer.
const SWELL_LIGHT: f32 = 0.09;

/// Strength of all waves, on the login screen and on the lock screen: how far they carry the characters and how much
/// they light them. 0 is still water, 1 is strong.
const WAVE_INTENSITY: f32 = 0.2;
/// Speed of all waves, on both screens. 1 crosses the screen in about 4 seconds, 0.5 in about 8.
const WAVE_SPEED: f32 = 0.5;

struct WaveShape {
    /// Columns per second, at full speed.
    speed: f32,
    /// Distance between two crests.
    length: f32,
    /// How far a crest carries the characters, at full intensity.
    carry: f32,
    /// How much a crest lights the characters, at full intensity.
    light: f32,
    /// Distance from the source where the wave has faded out.
    range: f32,
}

impl WaveShape {
    /// Half the thickness of a wave: it holds one high crest between two low ones.
    const fn reach(&self) -> f32 {
        self.length * 1.5
    }
}

/// Crosses the whole screen: by itself now and then, and for each key.
const EDGE_WAVE: WaveShape = WaveShape {
    speed: 65.0,
    length: 18.0,
    carry: 4.5,
    light: 0.75,
    range: f32::INFINITY,
};
/// Smaller, and fades out around the mouse.
const MOUSE_WAVE: WaveShape = WaveShape {
    speed: 48.0,
    length: 12.0,
    carry: 3.5,
    light: 0.7,
    range: 75.0,
};

/// Distance from the edge of the screen to the source of a wave: farther means straighter waves.
const SOURCE_DISTANCE: f32 = 45.0;
const SECONDS_BETWEEN_WAVES: Range<f32> = 9.0..24.0;
/// Fast typing makes many waves: more than this only looks like noise.
const MOST_EDGE_WAVES: usize = 32;

/// The mouse makes a new wave after this way, but not more often than this time.
const MOUSE_WAY_BETWEEN_WAVES: f32 = 5.0;
const SECONDS_BETWEEN_MOUSE_WAVES: f32 = 0.14;
/// A wave lights nothing at its source and reaches its full light here, so the mouse has no halo.
const DARK_AROUND_SOURCE: f32 = 22.0;

#[derive(Clone, Copy, PartialEq, Debug)]
struct Point {
    x: f32,
    y: f32,
}

impl Point {
    fn length(self) -> f32 {
        self.x.hypot(self.y)
    }

    fn minus(self, other: Self) -> Self {
        Self {
            x: self.x - other.x,
            y: self.y - other.y,
        }
    }

    /// Moves by `length` along `direction`, which can have any size.
    fn moved(self, direction: Self, length: f32) -> Self {
        let share = length / direction.length().max(f32::EPSILON);
        Self {
            x: self.x + direction.x * share,
            y: self.y + direction.y * share,
        }
    }
}

/// A character of the swarm at one moment. Places are not rounded, and can be outside of the screen.
pub struct Character {
    pub column: f32,
    pub row: f32,
    pub glyph: Glyph,
    /// From 0 to 1.
    pub light: f32,
}

struct Particle {
    /// Place on still water.
    home: Point,
    /// Columns per second, in each direction.
    velocity: Point,
    glyph: Glyph,
    still_light: f32,
}

struct Wave {
    shape: &'static WaveShape,
    source: Point,
    /// Distance that the highest crest has travelled from the source.
    travelled: f32,
}

impl Wave {
    /// Height of the water at a distance from the source: 1 on the crest, 0 where the wave is not.
    fn height(&self, distance: f32) -> f32 {
        let from_crest = distance - self.travelled;
        let reach = self.shape.reach();
        if from_crest.abs() >= reach {
            return 0.0;
        }
        let edges = (from_crest / reach * PI / 2.0).cos().powi(2);
        let fading = (1.0 - self.travelled / self.shape.range).clamp(0.0, 1.0);
        edges * fading * (from_crest / self.shape.length * TAU).cos()
    }

    /// How far a character at a distance from the source is carried away from it.
    fn carry(&self, distance: f32) -> f32 {
        self.height(distance) * self.shape.carry * WAVE_INTENSITY
    }

    /// Light on a character at a distance from the source.
    fn light(&self, distance: f32) -> f32 {
        let away_from_source = (distance / DARK_AROUND_SOURCE).min(1.0).powi(2);
        self.height(distance) * self.shape.light * WAVE_INTENSITY * away_from_source
    }
}

pub struct Swarm {
    size: Point,
    particles: Vec<Particle>,
    edge_waves: Vec<Wave>,
    mouse_waves: Vec<Wave>,
    /// Where the mouse made its last wave.
    last_mouse_source: Option<Point>,
    seconds_since_mouse_wave: f32,
    seconds: f32,
    seconds_to_next_wave: f32,
    random: Random,
}

impl Swarm {
    pub fn new(columns: usize, rows: usize, mut random: Random) -> Self {
        let size = Point {
            x: columns as f32,
            y: rows as f32 * ROW_HEIGHT,
        };
        let particles = (0..columns * rows / CELLS_PER_PARTICLE)
            .map(|_| Particle {
                home: Point {
                    x: random.between(0.0..size.x),
                    y: random.between(0.0..size.y),
                },
                velocity: random_velocity(&mut random),
                glyph: random_glyph(&mut random),
                // Squared: more characters deep in the water than near the surface
                still_light: STILL_LIGHT.start
                    + random.unit().powi(2) * (STILL_LIGHT.end - STILL_LIGHT.start),
            })
            .collect();
        Self {
            size,
            particles,
            edge_waves: Vec::new(),
            mouse_waves: Vec::new(),
            last_mouse_source: None,
            seconds_since_mouse_wave: SECONDS_BETWEEN_MOUSE_WAVES,
            seconds: 0.0,
            seconds_to_next_wave: random.between(SECONDS_BETWEEN_WAVES),
            random,
        }
    }

    /// Makes a wave where the mouse is, when it has moved far enough since the last one.
    pub fn move_mouse(&mut self, column: f32, row: f32) {
        let source = Point {
            x: column,
            y: row * ROW_HEIGHT,
        };
        let is_near = self
            .last_mouse_source
            .is_some_and(|last| source.minus(last).length() < MOUSE_WAY_BETWEEN_WAVES);
        if is_near || self.seconds_since_mouse_wave < SECONDS_BETWEEN_MOUSE_WAVES {
            return;
        }
        self.last_mouse_source = Some(source);
        self.seconds_since_mouse_wave = 0.0;
        // Half of the wave is out at once, so that it follows the hand without delay
        self.mouse_waves.push(Wave {
            shape: &MOUSE_WAVE,
            source,
            travelled: -MOUSE_WAVE.reach() / 2.0,
        });
    }

    /// Starts a wave at the edge of the screen. The direction is random on purpose: one direction for each key
    /// would show the password.
    pub fn start_edge_wave(&mut self) {
        if self.edge_waves.len() == MOST_EDGE_WAVES {
            return;
        }
        let angle = self.random.between(0.0..TAU);
        let direction = Point {
            x: angle.cos(),
            y: angle.sin(),
        };
        let centre = Point {
            x: self.size.x / 2.0,
            y: self.size.y / 2.0,
        };
        let to_edge = (centre.x / direction.x.abs()).min(centre.y / direction.y.abs());
        self.edge_waves.push(Wave {
            shape: &EDGE_WAVE,
            source: centre.moved(direction, to_edge + SOURCE_DISTANCE),
            travelled: SOURCE_DISTANCE - EDGE_WAVE.reach() / 2.0,
        });
    }

    pub fn step(&mut self, elapsed: f32) {
        self.seconds += elapsed;
        self.seconds_since_mouse_wave += elapsed;
        self.seconds_to_next_wave -= elapsed;
        if self.seconds_to_next_wave <= 0.0 {
            self.seconds_to_next_wave = self.random.between(SECONDS_BETWEEN_WAVES);
            self.start_edge_wave();
        }
        self.step_waves(elapsed);
        self.step_particles(elapsed);
    }

    fn step_waves(&mut self, elapsed: f32) {
        let longest_way = self.size.length() + SOURCE_DISTANCE;
        for waves in [&mut self.edge_waves, &mut self.mouse_waves] {
            for wave in waves.iter_mut() {
                wave.travelled += wave.shape.speed * WAVE_SPEED * elapsed;
            }
            waves.retain(|wave| {
                wave.travelled < wave.shape.range.min(longest_way + wave.shape.reach())
            });
        }
    }

    fn step_particles(&mut self, elapsed: f32) {
        for Particle {
            home,
            velocity,
            glyph,
            ..
        } in &mut self.particles
        {
            // Leaves on one side, comes back on the other
            home.x = (home.x + velocity.x * elapsed).rem_euclid(self.size.x);
            home.y = (home.y + velocity.y * elapsed).rem_euclid(self.size.y);
            if self.random.unit() < CHANGES_PER_SECOND * elapsed {
                *glyph = random_glyph(&mut self.random);
            }
        }
    }

    /// The characters where the waves have carried them.
    pub fn characters(&self) -> impl Iterator<Item = Character> {
        self.particles.iter().map(|particle| {
            let home = particle.home;
            let mut place = home;
            let mut light = particle.still_light + self.swell(home) * SWELL_LIGHT;
            for wave in self.edge_waves.iter().chain(&self.mouse_waves) {
                let from_source = home.minus(wave.source);
                let distance = from_source.length();
                place = place.moved(from_source, wave.carry(distance));
                light += wave.light(distance);
            }
            Character {
                column: place.x,
                row: place.y / ROW_HEIGHT,
                glyph: particle.glyph,
                light: light.clamp(0.0, 1.0),
            }
        })
    }

    /// Height of the small swell, from -1 to 1.
    fn swell(&self, place: Point) -> f32 {
        let across = (place.x * 0.11 + place.y * 0.05 + self.seconds * 0.9).sin();
        let along = (place.y * 0.13 - place.x * 0.04 + self.seconds * 0.6).sin();
        (across + along) / 2.0
    }
}

/// All characters of the swarm. The place of a character here is the index of its glyph.
pub fn alphabet() -> String {
    [SYMBOLS, KOREAN, CHINESE].concat().into_iter().collect()
}

fn random_velocity(random: &mut Random) -> Point {
    let speed = random.between(FLOAT_SPEED);
    let (down, across) = random.between(0.0..TAU).sin_cos();
    Point {
        x: across * speed,
        y: down * speed,
    }
}

fn random_glyph(random: &mut Random) -> Glyph {
    let share = random.unit();
    let (group, group_start) = if share < CHINESE_SHARE {
        (CHINESE, SYMBOLS.len() + KOREAN.len())
    } else if share < CHINESE_SHARE + KOREAN_SHARE {
        (KOREAN, SYMBOLS.len())
    } else {
        (SYMBOLS, 0)
    };
    let place = random.index(group.len());
    Glyph {
        index: group_start + place,
        character: group[place],
        is_wide: group_start >= SYMBOLS.len(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FRAME: f32 = 1.0 / 30.0;

    fn swarm_without_own_waves(seed: u64) -> Swarm {
        let mut swarm = Swarm::new(160, 50, Random::from_seed(seed));
        swarm.seconds_to_next_wave = f32::MAX;
        swarm
    }

    fn step_for(swarm: &mut Swarm, seconds: f32) {
        for _ in 0..(seconds / FRAME) as usize {
            swarm.step(FRAME);
        }
    }

    #[test]
    fn wave_is_highest_on_its_crest_and_absent_far_from_it() {
        let wave = Wave {
            shape: &EDGE_WAVE,
            source: Point { x: 0.0, y: 0.0 },
            travelled: 100.0,
        };

        assert!((wave.height(100.0) - 1.0).abs() < 1e-6);
        assert!(wave.height(100.0 + EDGE_WAVE.length / 2.0) < 0.0);
        assert_eq!(wave.height(100.0 + EDGE_WAVE.reach()), 0.0);
        assert_eq!(wave.height(0.0), 0.0);
    }

    #[test]
    fn edge_wave_enters_from_outside_and_disappears_after_crossing() {
        for seed in 1..50 {
            let mut swarm = swarm_without_own_waves(seed);
            swarm.start_edge_wave();
            let source = swarm.edge_waves[0].source;
            assert!(!(0.0..160.0).contains(&source.x) || !(0.0..100.0).contains(&source.y));

            step_for(&mut swarm, 6.0 / WAVE_SPEED);
            assert!(swarm.edge_waves.is_empty());
        }
    }

    #[test]
    fn a_wave_starts_by_itself_after_a_while() {
        let mut swarm = swarm_without_own_waves(3);
        swarm.seconds_to_next_wave = 1.0;

        step_for(&mut swarm, 1.5);

        assert_eq!(swarm.edge_waves.len(), 1);
        assert!(SECONDS_BETWEEN_WAVES.start - 1.0 < swarm.seconds_to_next_wave);
    }

    #[test]
    fn characters_float_in_all_directions_and_stay_spread() {
        let mut swarm = swarm_without_own_waves(3);
        let velocities: Vec<Point> = swarm
            .particles
            .iter()
            .map(|particle| particle.velocity)
            .collect();
        for is_in_quarter in [
            |velocity: &Point| velocity.x > 0.0 && velocity.y > 0.0,
            |velocity: &Point| velocity.x > 0.0 && velocity.y < 0.0,
            |velocity: &Point| velocity.x < 0.0 && velocity.y > 0.0,
            |velocity: &Point| velocity.x < 0.0 && velocity.y < 0.0,
        ] {
            let count = velocities
                .iter()
                .filter(|velocity| is_in_quarter(velocity))
                .count();
            assert!(count > velocities.len() / 6);
        }
        assert!(
            velocities
                .iter()
                .all(|velocity| (0.39..4.01).contains(&velocity.length()))
        );

        step_for(&mut swarm, 60.0);

        let on_the_left = swarm
            .particles
            .iter()
            .filter(|particle| particle.home.x < 80.0)
            .count();
        let half = swarm.particles.len() / 2;
        assert!(on_the_left.abs_diff(half) < half / 5);
    }

    #[test]
    fn moving_mouse_makes_waves_at_its_place_and_a_still_mouse_makes_none() {
        let mut swarm = swarm_without_own_waves(3);
        swarm.move_mouse(80.0, 25.0);
        assert_eq!(swarm.mouse_waves[0].source, Point { x: 80.0, y: 50.0 });

        step_for(&mut swarm, 0.5);
        swarm.move_mouse(81.0, 25.0);
        assert_eq!(swarm.mouse_waves.len(), 1);

        swarm.move_mouse(90.0, 25.0);
        assert_eq!(swarm.mouse_waves.len(), 2);

        step_for(&mut swarm, 3.0 / WAVE_SPEED);
        assert!(swarm.mouse_waves.is_empty());
    }

    #[test]
    fn mouse_wave_moves_the_characters_near_the_mouse_without_lighting_them() {
        let wave = Wave {
            shape: &MOUSE_WAVE,
            source: Point { x: 0.0, y: 0.0 },
            travelled: 5.0,
        };
        assert!(wave.height(5.0) > 0.9);
        assert!(wave.light(5.0) < 0.05);

        let later = Wave {
            travelled: 30.0,
            ..wave
        };
        assert!(later.light(30.0) > 0.4 * MOUSE_WAVE.light * WAVE_INTENSITY);
    }

    #[test]
    fn alphabet_has_no_character_twice_and_little_chinese() {
        let alphabet: Vec<char> = alphabet().chars().collect();
        let mut sorted = alphabet.clone();
        sorted.sort_unstable();
        sorted.dedup();
        assert_eq!(sorted.len(), alphabet.len());

        let mut random = Random::from_seed(5);
        let glyphs: Vec<Glyph> = (0..10_000).map(|_| random_glyph(&mut random)).collect();
        assert!(
            glyphs
                .iter()
                .all(|glyph| alphabet[glyph.index] == glyph.character)
        );

        let share = |group: &[char]| {
            let count = glyphs
                .iter()
                .filter(|glyph| group.contains(&glyph.character))
                .count();
            count as f32 / glyphs.len() as f32
        };
        assert!((share(CHINESE) - CHINESE_SHARE).abs() < 0.01);
        assert!((share(KOREAN) - KOREAN_SHARE).abs() < 0.02);
    }
}
