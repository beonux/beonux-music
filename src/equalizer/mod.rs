// SPDX-License-Identifier: MIT OR Apache-2.0
//! Ten sliders for the sound, from low to high.
//!
//! [`Levels`] is what a person sets, and [`Equalizer`] does it to the sound. When a slider
//! goes up, everything goes down by as much as the loudest tone would be too loud. So the
//! music is never torn, and nobody has to find a second slider for that.

mod filter;

use filter::Filter;

/// How many sliders there are.
pub const SLIDERS: usize = 10;

/// The tone in the middle of each slider, in swings per second. Each is twice the last one.
pub const TONES: [f32; SLIDERS] = [
    31.25, 62.5, 125.0, 250.0, 500.0, 1_000.0, 2_000.0, 4_000.0, 8_000.0, 16_000.0,
];

/// A slider goes so many decibels up or down.
pub const MOST: i8 = 12;

/// The sound changes in steps of so many frames, and a slider moves so far in one of them.
/// From one end to the other it takes at most 0.35 seconds, and nobody hears a crack.
const STEP: usize = 64;
const PACE: f32 = 0.25;

/// Where the ten sliders stand, in decibels.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Levels([i8; SLIDERS]);

impl Levels {
    /// Sliders that stand like this. What is too high or too low goes to the end.
    #[must_use]
    pub fn new(levels: [i8; SLIDERS]) -> Self {
        Self(levels.map(|level| level.clamp(-MOST, MOST)))
    }

    /// Where each of them stands.
    #[must_use]
    pub fn all(self) -> [i8; SLIDERS] {
        self.0
    }

    /// The same, with one slider at another place. Nothing changes when there is no such one.
    #[must_use]
    pub fn moved(mut self, slider: usize, level: i8) -> Self {
        if let Some(place) = self.0.get_mut(slider) {
            *place = level.clamp(-MOST, MOST);
        }
        self
    }

    /// Whether the sound stays as it is.
    #[must_use]
    pub fn is_flat(self) -> bool {
        self == Self::default()
    }

    /// One line of text, to keep.
    #[must_use]
    pub fn line(self) -> String {
        self.0.map(|level| level.to_string()).join(" ")
    }

    /// Read that line. Nothing when it is not one.
    #[must_use]
    pub fn from_line(line: &str) -> Option<Self> {
        let levels: Vec<i8> = line
            .split(' ')
            .map(|word| word.parse().ok())
            .collect::<Option<_>>()?;
        <[i8; SLIDERS]>::try_from(levels).ok().map(Self::new)
    }

    /// The line through the sliders, for a window that draws it.
    #[must_use]
    pub fn curve(self) -> Curve {
        Curve(filters(&gains(self, RATE), RATE))
    }
}

/// How much louder each tone gets, apart from what everything goes down by.
#[derive(Clone, Debug)]
pub struct Curve([Filter; SLIDERS]);

impl Curve {
    /// For this tone, in decibels.
    #[must_use]
    pub fn at(&self, tone: f32) -> f32 {
        decibels(response(&self.0, tone, RATE))
    }
}

/// The shape is that of a sound with so many frames in a second.
const RATE: u32 = 48_000;

/// Ready places for the sliders.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Preset {
    /// The sound as it was made.
    Flat,
    /// For small loudspeakers.
    Bass,
    /// For speech, and for songs whose words one wants to follow.
    Voices,
    /// For old recordings, and for ears that miss the high tones.
    Treble,
}

impl Preset {
    /// All of them, in the order of a menu.
    pub const ALL: [Self; 4] = [Self::Flat, Self::Bass, Self::Voices, Self::Treble];

    /// Its name in English.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Flat => "Flat",
            Self::Bass => "More bass",
            Self::Voices => "Clearer voices",
            Self::Treble => "More treble",
        }
    }

    /// Where its sliders stand.
    #[must_use]
    pub const fn levels(self) -> Levels {
        Levels(match self {
            Self::Flat => [0; SLIDERS],
            Self::Bass => [6, 6, 5, 3, 1, 0, 0, 0, 0, 0],
            Self::Voices => [-6, -4, -2, 0, 2, 4, 5, 4, 1, 0],
            Self::Treble => [0, 0, 0, 0, 0, 1, 2, 4, 6, 6],
        })
    }
}

fn filters(levels: &[f32; SLIDERS], rate: u32) -> [Filter; SLIDERS] {
    std::array::from_fn(|slider| Filter::new(TONES[slider], levels[slider], rate))
}

fn decibels(times: f64) -> f32 {
    20.0 * times.log10() as f32
}

/// Each filter also changes the tones of its neighbours. So a few rounds look at what comes out
/// at each slider, and correct the filters until the sound goes through all of them.
const ROUNDS: usize = 16;
const CORRECTION: f32 = 0.8;

/// No filter goes further than that to make up for its neighbours.
const FURTHEST: f32 = 30.0;

/// What each filter must do, so that every slider gets its level.
fn gains(levels: Levels, rate: u32) -> [f32; SLIDERS] {
    let wanted = levels.0.map(f32::from);
    let mut gains = wanted;
    for _ in 0..ROUNDS {
        let filters = filters(&gains, rate);
        for ((gain, wanted), tone) in gains.iter_mut().zip(wanted).zip(TONES) {
            let missing = wanted - decibels(response(&filters, tone, rate));
            *gain = (*gain + CORRECTION * missing).clamp(-FURTHEST, FURTHEST);
        }
    }
    gains
}

/// How many times as loud this tone gets.
fn response(filters: &[Filter], tone: f32, rate: u32) -> f64 {
    filters
        .iter()
        .map(|filter| filter.response(tone, rate))
        .product()
}

/// So many tones are tried to find the loudest one: eight between two sliders.
const TRIED: usize = 8 * SLIDERS;

/// As much as the loudest tone must go down, as a factor.
fn room(levels: &[f32; SLIDERS], rate: u32) -> f32 {
    let filters = filters(levels, rate);
    let tones = (0..TRIED).map(|at| TONES[0] * (at as f32 / 8.0).exp2());
    let loudest = tones
        .map(|tone| response(&filters, tone, rate))
        .fold(1.0, f64::max);
    (1.0 / loudest) as f32
}

/// Changes the sound of a player, piece by piece.
#[derive(Clone, Debug, Default)]
pub struct Equalizer {
    levels: Levels,
    /// What the filters do for that.
    wanted: [f32; SLIDERS],
    /// Where they are on their way there.
    now: [f32; SLIDERS],
    /// The factor for everything.
    loudness: f32,
    rate: u32,
    filters: Vec<Filter>,
    /// What the filters remember, for each channel.
    past: Vec<[filter::Past; SLIDERS]>,
}

impl Equalizer {
    /// From now on the sound goes there, without a crack.
    pub fn set(&mut self, levels: Levels) {
        self.levels = levels;
        self.wanted = gains(levels, self.rate);
    }

    /// Where the sliders stand.
    #[must_use]
    pub fn levels(&self) -> Levels {
        self.levels
    }

    /// Change a piece of sound: values of 32 bits, one for each channel in turn. When all
    /// sliders stand in the middle, not a single bit changes.
    pub fn pass(&mut self, sound: &mut [u8], channels: usize, rate: u32) {
        if channels == 0 || self.is_idle() {
            return;
        }
        if rate != self.rate || channels != self.past.len() {
            self.begin(channels, rate);
        }
        for step in sound.chunks_mut(4 * channels * STEP) {
            self.go_on();
            for frame in step.chunks_exact_mut(4 * channels) {
                self.change(frame);
            }
        }
    }

    /// Whether it leaves the sound alone.
    #[must_use]
    pub fn is_idle(&self) -> bool {
        self.levels.is_flat() && self.is_there()
    }

    fn is_there(&self) -> bool {
        self.now == self.wanted
    }

    /// Another kind of sound: what was heard before says nothing about it.
    fn begin(&mut self, channels: usize, rate: u32) {
        self.past = vec![Default::default(); channels];
        self.rate = rate;
        self.wanted = gains(self.levels, rate);
        self.filters = filters(&self.now, rate).into();
        self.loudness = room(&self.now, rate);
    }

    /// Move every slider one step nearer to its place.
    fn go_on(&mut self) {
        if self.is_there() {
            return;
        }
        for (now, wanted) in self.now.iter_mut().zip(self.wanted) {
            let way = wanted - *now;
            let is_near = way.abs() <= PACE;
            *now = if is_near {
                wanted
            } else {
                *now + PACE.copysign(way)
            };
        }
        self.filters = filters(&self.now, self.rate).into();
        self.loudness = room(&self.now, self.rate);
    }

    fn change(&mut self, frame: &mut [u8]) {
        for (value, past) in frame.chunks_exact_mut(4).zip(&mut self.past) {
            let heard = f32::from_le_bytes([value[0], value[1], value[2], value[3]]);
            // A broken value would stay in the filters for ever.
            let heard = if heard.is_finite() { heard } else { 0.0 };
            let filters = self.filters.iter().zip(past);
            let changed = filters
                .fold(f64::from(heard * self.loudness), |value, (filter, past)| {
                    filter.pass(value, past)
                });
            value.copy_from_slice(&(changed as f32).to_le_bytes());
        }
    }
}

#[cfg(test)]
mod tests;
