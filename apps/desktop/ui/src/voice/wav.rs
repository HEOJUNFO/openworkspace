//! Recordings as files, and how loud they are. What is written is byte for byte what the page writes.

use super::{BARS, HIGHEST, Samples};

/// The file: 44 bytes that say what it is, then the samples.
pub fn write(sound: &Samples) -> Vec<u8> {
    let size = (sound.values.len() * 2) as u32;
    let mut file = Vec::with_capacity(44 + size as usize);
    file.extend(b"RIFF");
    file.extend((36 + size).to_le_bytes());
    file.extend(b"WAVEfmt ");
    file.extend(16u32.to_le_bytes());
    // Plain samples, one channel.
    file.extend(1u16.to_le_bytes());
    file.extend(1u16.to_le_bytes());
    file.extend(sound.rate.to_le_bytes());
    file.extend((sound.rate * 2).to_le_bytes());
    file.extend(2u16.to_le_bytes());
    file.extend(16u16.to_le_bytes());
    file.extend(b"data");
    file.extend(size.to_le_bytes());
    file.extend(sound.values.iter().flat_map(|value| value.to_le_bytes()));
    file
}

/// Reads a WAV file of plain samples: 8, 16, 24 or 32 bits, or numbers with a point, of any channels, which are mixed
/// into one.
pub fn read(file: &[u8]) -> Option<Samples> {
    let number = |at: usize| Some(u32::from_le_bytes(file.get(at..at + 4)?.try_into().ok()?));
    let short = |at: usize| Some(u16::from_le_bytes(file.get(at..at + 2)?.try_into().ok()?));
    if file.get(..4)? != b"RIFF" || file.get(8..12)? != b"WAVE" {
        return None;
    }
    let (mut at, mut format) = (12, None);
    loop {
        let (name, size) = (file.get(at..at + 4)?, number(at + 4)? as usize);
        let from = at + 8;
        if name == b"fmt " {
            // The long form says at its end which of the two it is.
            let kind = match short(from)? {
                0xfffe => short(from + 24)?,
                kind => kind,
            };
            let (channels, rate, bits) = (short(from + 2)?, number(from + 4)?, short(from + 14)?);
            format = Some((kind, usize::from(channels), rate, bits));
        } else if name == b"data" {
            let (kind, channels, rate, bits) = format?;
            // Who writes while it records may leave the size open: what is there is what plays.
            let data = &file[from..from.saturating_add(size).min(file.len())];
            let values = values(data, kind, bits)?;
            if channels == 0 || rate == 0 {
                return None;
            }
            let mix = |part: &[f32]| (part.iter().sum::<f32>() / channels as f32 * 32_767.) as i16;
            return Some(Samples {
                rate,
                values: values.chunks_exact(channels).map(mix).collect(),
            });
        }
        at = from.checked_add(size)?.checked_add(size % 2)?;
    }
}

/// Every value from -1 to 1.
fn values(data: &[u8], kind: u16, bits: u16) -> Option<Vec<f32>> {
    let whole = |bytes: &[u8]| {
        // The bytes of a value stand at the top of 32 bits, so that its sign is kept.
        let mut wide = [0; 4];
        wide[4 - bytes.len()..].copy_from_slice(bytes);
        i32::from_le_bytes(wide) as f32 / 2_147_483_648.
    };
    Some(match (kind, bits) {
        (1, 8) => data.iter().map(|it| f32::from(*it) / 128. - 1.).collect(),
        (1, 16 | 24 | 32) => data
            .chunks_exact(usize::from(bits / 8))
            .map(whole)
            .collect(),
        (3, 32) => data
            .as_chunks()
            .0
            .iter()
            .map(|it| f32::from_le_bytes(*it).clamp(-1., 1.))
            .collect(),
        _ => return None,
    })
}

/// How loud something is, from 0 to 1.
pub fn level(values: &[i16]) -> f32 {
    let squares = values.iter().map(|it| (f32::from(*it) / 32_768.).powi(2));
    (squares.sum::<f32>() / values.len().max(1) as f32).sqrt()
}

/// How loud a recording is over time: the loudest of each stretch. The root lifts quiet speech, which would be a flat
/// line beside one loud word.
pub fn bars(sound: &Samples) -> Vec<i64> {
    let piece = (sound.rate / 25).max(1) as usize;
    let height = |values| ((level(values).sqrt() * HIGHEST as f32).round() as i64).min(HIGHEST);
    let all: Vec<i64> = sound.values.chunks(piece).map(height).collect();
    if all.len() <= BARS {
        return all;
    }
    let stretch = |bar: usize| {
        let from = bar * all.len() / BARS;
        let to = ((bar + 1) * all.len() / BARS).max(from + 1);
        all[from..to].iter().copied().max().unwrap_or(0)
    };
    (0..BARS).map(stretch).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sound(rate: u32, values: &[i16]) -> Samples {
        let values = values.to_vec();
        Samples { rate, values }
    }

    #[test]
    fn a_recording_is_the_file_the_page_writes() {
        let file = write(&sound(16_000, &[1, -2]));
        let head: Vec<u8> = [
            &b"RIFF"[..],
            &[40, 0, 0, 0],
            b"WAVEfmt ",
            &[16, 0, 0, 0, 1, 0, 1, 0],
            &[0x80, 0x3e, 0, 0, 0, 0x7d, 0, 0, 2, 0, 16, 0],
            b"data",
            &[4, 0, 0, 0, 1, 0, 0xfe, 0xff],
        ]
        .concat();
        assert_eq!(file, head);
    }

    #[test]
    fn a_file_is_read_again() {
        let made = sound(24_000, &[0, 1000, -1000, 32_000, -32_000]);
        let read = read(&write(&made)).unwrap();
        assert_eq!(read.rate, 24_000);
        let near = |(a, b): (&i16, &i16)| (i32::from(*a) - i32::from(*b)).abs() <= 1;
        assert!(read.values.iter().zip(&made.values).all(near), "{read:?}");
    }

    #[test]
    fn two_channels_become_one_and_an_open_size_plays_what_is_there() {
        let mut file = write(&sound(8_000, &[2000, 4000, -2000, -4000]));
        file[22] = 2;
        file[40..44].copy_from_slice(&u32::MAX.to_le_bytes());
        let read = read(&file).unwrap();
        assert_eq!(read.values.len(), 2);
        assert!((read.values[0] - 3000).abs() <= 1 && (read.values[1] + 3000).abs() <= 1);
    }

    #[test]
    fn what_is_no_recording_is_none() {
        for file in [
            &b""[..],
            b"RIFF",
            b"ID3\x04 and what follows it in a song",
            &[0; 60],
        ] {
            assert_eq!(read(file), None);
        }
        let file = write(&sound(16_000, &[1, 2, 3]));
        for end in 0..file.len() {
            // Cut off anywhere it is read as far as it goes, or not at all.
            let _ = read(&file[..end]);
        }
    }

    #[test]
    fn a_long_recording_has_as_many_bars_as_the_server_keeps() {
        let loud = |at: usize| if at < 160_000 { 100 } else { 16_000 };
        let values: Vec<i16> = (0..320_000).map(loud).collect();
        let bars = bars(&sound(16_000, &values));
        assert_eq!(bars.len(), BARS);
        assert!(
            bars[0] < 100 && bars[63] > 600 && bars[63] <= HIGHEST,
            "{bars:?}"
        );
        assert_eq!(super::bars(&sound(16_000, &[0; 640])), [0]);
        assert_eq!(super::bars(&sound(16_000, &[])), [0i64; 0]);
    }
}
