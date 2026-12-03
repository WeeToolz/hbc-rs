//! Samples for the Reborn Wii Remote speaker test.

use alloc::vec::Vec;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum TestFormat {
    Adpcm,
    Pcm,
}

impl TestFormat {
    pub const fn sample_rate(self) -> u32 {
        match self {
            Self::Adpcm => 6_000,
            Self::Pcm => 3_000,
        }
    }
}

#[derive(Clone, Copy)]
struct Note {
    frequency: f32,
    start: f32,
    length: f32,
}

const TEST_NOTES: [Note; 5] = [
    Note {
        frequency: 523.0,
        start: 0.0,
        length: 0.18,
    },
    Note {
        frequency: 659.0,
        start: 0.2,
        length: 0.18,
    },
    Note {
        frequency: 784.0,
        start: 0.4,
        length: 0.18,
    },
    Note {
        frequency: 1047.0,
        start: 0.6,
        length: 0.18,
    },
    Note {
        frequency: 784.0,
        start: 0.85,
        length: 0.6,
    },
];

/// Generate the same signed mono PCM tune for either Reborn speaker format.
pub fn test_tune(format: TestFormat) -> Result<Vec<i16>, alloc::collections::TryReserveError> {
    let rate = format.sample_rate();
    let end = TEST_NOTES
        .iter()
        .fold(0.0f32, |end, note| end.max(note.start + note.length));
    let count = (end * rate as f32) as usize + 1;
    let mut samples = Vec::new();
    samples.try_reserve_exact(count)?;
    for index in 0..count {
        let time = index as f32 / rate as f32;
        let mut value = 0.0f32;
        for note in TEST_NOTES {
            let elapsed = time - note.start;
            if elapsed < 0.0 || elapsed >= note.length {
                continue;
            }
            let fade = 0.012f32;
            let envelope = if elapsed < fade {
                0.5 - 0.5 * libm::cosf(core::f32::consts::PI * elapsed / fade)
            } else if note.length - elapsed < fade {
                0.5 - 0.5 * libm::cosf(core::f32::consts::PI * (note.length - elapsed) / fade)
            } else {
                1.0
            };
            value += envelope * libm::sinf(2.0 * core::f32::consts::PI * note.frequency * elapsed);
        }
        samples.push((value.clamp(-1.0, 1.0) * 16_000.0) as i16);
    }
    Ok(samples)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_tunes_have_reborn_rates_and_bounded_samples() {
        for (format, expected_length) in [(TestFormat::Adpcm, 8701), (TestFormat::Pcm, 4351)] {
            let samples = test_tune(format).unwrap();
            assert_eq!(samples.len(), expected_length);
            assert_eq!(samples[0], 0);
            assert!(samples.iter().all(|sample| sample.abs() <= 16_000));
            assert!(samples.iter().any(|sample| *sample > 15_000));
            assert!(samples.iter().any(|sample| *sample < -15_000));
            assert_eq!(samples[(format.sample_rate() as f32 * 0.19) as usize], 0);
        }
    }

    #[test]
    fn test_tune_matches_samples_from_reborn_c() {
        let positions = [0, 10, 60, 123, 600, 1200, 2550, 4000];
        for (format, expected) in [
            (
                TestFormat::Adpcm,
                [0, -540, 14810, -15744, 15216, 0, -9405, -15217],
            ),
            (TestFormat::Pcm, [0, -2855, 3979, 5608, 0, 0, 0, -6502]),
        ] {
            let samples = test_tune(format).unwrap();
            for (position, value) in positions.into_iter().zip(expected) {
                assert!((i32::from(samples[position]) - value).abs() <= 2);
            }
        }
    }
}
