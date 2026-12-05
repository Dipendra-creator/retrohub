//! Brambleland's music, composed for this game.
//!
//! Each channel is a list of notes: `C5:2` is C in octave 5 held for two
//! sixteenth notes, `-:4` a rest, a bare note lasts one sixteenth. Drums use
//! `k` (kick), `s` (snare), `h` (hat). Channels loop on their own, so a short
//! drum pattern repeats under a long melody.

#[derive(Clone, Copy, PartialEq, Eq, Debug, serde::Serialize, serde::Deserialize)]
pub enum Song {
    Title,
    Meadow,
    Cave,
    Castle,
    Sky,
    Ash,
    Boss,
    Comet,
    Clear,
    WorldClear,
    Death,
    GameOver,
    Ending,
}

pub struct SongDef {
    pub song: Song,
    pub bpm: f32,
    pub looping: bool,
    /// Lead, harmony, bass, drums.
    pub chans: [&'static str; 4],
}

pub const SONGS: &[SongDef] = &[
    SongDef {
        song: Song::Title,
        bpm: 112.0,
        looping: true,
        chans: [
            "B4:2 D5:2 G5:4 F#5:2 E5:2 D5:4 | E5:2 G5:2 B5:4 A5:8 | G5:2 F#5:2 E5:2 D5:2 C5:2 B4:2 A4:4 | B4:4 G4:4 A4:8 |
             B4:2 D5:2 G5:4 F#5:2 G5:2 A5:4 | B5:2 A5:2 G5:2 E5:2 D5:8 | C5:2 E5:2 A5:4 G5:2 F#5:2 E5:4 | F#5:4 A5:4 G5:8",
            "D4:8 B3:8 | G4:8 E4:8 | E4:8 C4:8 | F#4:8 D4:8 | D4:8 B3:8 | G4:8 E4:8 | E4:8 C4:8 | C4:8 B3:8",
            "G2:4 D3:4 G2:4 D3:4 | E2:4 B2:4 E2:4 B2:4 | C3:4 G3:4 C3:4 G3:4 | D3:4 A2:4 D3:4 F#2:4 |
             G2:4 D3:4 G2:4 D3:4 | E2:4 B2:4 E2:4 B2:4 | A2:4 E3:4 A2:4 C3:4 | D3:4 D2:4 G2:8",
            "k:4 h:4 s:4 h:4",
        ],
    },
    SongDef {
        song: Song::Meadow,
        bpm: 132.0,
        looping: true,
        chans: [
            "E5:2 G5:2 A5:2 G5:2 E5:2 C5:2 D5:4 | E5:2 D5:2 C5:2 A4:2 G4:4 -:4 | A4:2 C5:2 D5:2 E5:2 G5:3 E5:1 D5:4 | C5:2 D5:2 E5:2 C5:2 D5:8 |
             E5:2 G5:2 A5:2 C6:2 B5:2 A5:2 G5:4 | A5:2 G5:2 E5:2 C5:2 D5:4 E5:4 | F5:2 E5:2 D5:2 C5:2 A4:2 C5:2 D5:2 E5:2 | C5:6 G4:2 C5:8",
            "-:2 E4:2 -:2 G4:2 -:2 E4:2 -:2 G4:2 | -:2 C4:2 -:2 E4:2 -:2 C4:2 -:2 E4:2 | -:2 A3:2 -:2 C4:2 -:2 A3:2 -:2 C4:2 | -:2 B3:2 -:2 D4:2 -:2 B3:2 -:2 D4:2 |
             -:2 E4:2 -:2 G4:2 -:2 E4:2 -:2 G4:2 | -:2 C4:2 -:2 E4:2 -:2 C4:2 -:2 E4:2 | -:2 A3:2 -:2 C4:2 -:2 B3:2 -:2 D4:2 | -:2 E4:2 -:2 G4:2 E4:8",
            "C3:2 G3:2 C3:2 G3:2 C3:2 G3:2 E3:2 G3:2 | A2:2 E3:2 A2:2 E3:2 A2:2 E3:2 C3:2 E3:2 | F2:2 C3:2 F2:2 C3:2 F2:2 C3:2 A2:2 C3:2 | G2:2 D3:2 G2:2 D3:2 G2:2 D3:2 B2:2 D3:2 |
             C3:2 G3:2 C3:2 G3:2 C3:2 G3:2 E3:2 G3:2 | A2:2 E3:2 A2:2 E3:2 A2:2 E3:2 C3:2 E3:2 | F2:2 C3:2 F2:2 C3:2 G2:2 D3:2 G2:2 B2:2 | C3:2 G3:2 C3:2 G3:2 C3:4 -:4",
            "k:2 h:2 s:2 h:2 k:2 k:2 s:2 h:2",
        ],
    },
    SongDef {
        song: Song::Cave,
        bpm: 96.0,
        looping: true,
        chans: [
            "A4:4 -:2 C5:2 E5:4 -:4 | D5:4 -:2 C5:2 B4:8 | A4:4 -:2 C5:2 E5:4 G5:4 | F5:6 E5:2 D5:8 |
             E5:4 -:2 D5:2 C5:4 -:4 | B4:4 -:2 C5:2 A4:8 | G4:4 A4:4 B4:4 C5:4 | A4:16",
            "A3:2 C4:2 E4:2 C4:2 A3:2 C4:2 E4:2 C4:2 | G3:2 B3:2 D4:2 B3:2 G3:2 B3:2 D4:2 B3:2 | F3:2 A3:2 C4:2 A3:2 F3:2 A3:2 C4:2 A3:2 | E3:2 G#3:2 B3:2 G#3:2 E3:2 G#3:2 B3:2 G#3:2 |
             A3:2 C4:2 E4:2 C4:2 A3:2 C4:2 E4:2 C4:2 | E3:2 G#3:2 B3:2 G#3:2 E3:2 G#3:2 B3:2 G#3:2 | F3:2 A3:2 C4:2 A3:2 G3:2 B3:2 D4:2 B3:2 | A3:2 C4:2 E4:2 C4:2 A3:8",
            "A2:8 E3:8 | G2:8 D3:8 | F2:8 C3:8 | E2:8 B2:8 | A2:8 E3:8 | E2:8 G#2:8 | F2:8 G2:8 | A2:16",
            "k:4 -:4 h:4 -:4",
        ],
    },
    SongDef {
        song: Song::Castle,
        bpm: 120.0,
        looping: true,
        chans: [
            "D5:8 F5:8 | E5:8 A4:8 | Bb4:8 D5:8 | C#5:16 | D5:4 F5:4 A5:4 G5:4 | F5:4 E5:4 D5:8 | Bb4:4 C5:4 D5:4 E5:4 | C#5:8 A4:8",
            "F4:16 | E4:16 | D4:16 | E4:16 | F4:16 | A4:16 | F4:16 | E4:16",
            "D2 D2 D3 D2 D2 D2 C3 D2 D2 D2 Bb2 D2 D2 D2 A2 C3 | D2 D2 D3 D2 D2 D2 C3 D2 D2 D2 Bb2 D2 D2 D2 A2 C3 |
             Bb1 Bb1 Bb2 Bb1 Bb1 Bb1 A2 Bb1 Bb1 Bb1 F2 Bb1 Bb1 Bb1 E2 G2 | A1 A1 A2 A1 A1 A1 G2 A1 A1 A1 E2 A1 C#2 C#2 E2 G2",
            "k:2 h:2 h:2 h:2 s:2 h:2 h:2 h:2",
        ],
    },
    SongDef {
        song: Song::Sky,
        bpm: 150.0,
        looping: true,
        chans: [
            "F5:4 A5:4 C6:4 | Bb5:6 A5:2 G5:4 | A5:4 F5:4 D5:4 | C5:12 | D5:4 F5:4 Bb5:4 | A5:6 G5:2 F5:4 | G5:4 E5:4 C5:4 | F5:12",
            "-:4 A4:4 A4:4 | -:4 D4:4 D4:4 | -:4 F4:4 F4:4 | -:4 E4:4 E4:4 | -:4 D4:4 D4:4 | -:4 C4:4 C4:4 | -:4 Bb4:4 Bb4:4 | -:4 A4:4 A4:4",
            "F2:4 C3:4 C3:4 | Bb2:4 F3:4 F3:4 | D2:4 A2:4 A2:4 | C3:4 G3:4 G3:4 | Bb2:4 F3:4 F3:4 | F2:4 C3:4 C3:4 | C3:4 G3:4 G3:4 | F2:4 C3:4 F3:4",
            "k:4 h:4 h:4",
        ],
    },
    SongDef {
        song: Song::Ash,
        bpm: 138.0,
        looping: true,
        chans: [
            "E5:3 G5:3 B5:2 A5:4 G5:4 | F#5:3 G5:3 A5:2 B5:8 | C6:3 B5:3 A5:2 G5:4 E5:4 | F#5:4 D5:4 F#5:8 |
             E5:3 G5:3 B5:2 E6:4 D6:4 | B5:3 A5:3 G5:2 A5:8 | C6:4 B5:4 A5:4 G5:4 | F#5:8 D#5:8",
            "B3:2 -:2 B3:2 -:2 B3:2 -:2 B3:2 -:2 | B3:2 -:2 B3:2 -:2 B3:2 -:2 B3:2 -:2 | G3:2 -:2 G3:2 -:2 G3:2 -:2 G3:2 -:2 | A3:2 -:2 A3:2 -:2 A3:2 -:2 A3:2 -:2 |
             B3:2 -:2 B3:2 -:2 B3:2 -:2 B3:2 -:2 | B3:2 -:2 B3:2 -:2 B3:2 -:2 B3:2 -:2 | G3:2 -:2 G3:2 -:2 G3:2 -:2 G3:2 -:2 | F#3:2 -:2 F#3:2 -:2 F#3:2 -:2 F#3:2 -:2",
            "E2:2 E2:2 E3:2 E2:2 G2:2 E2:2 B2:2 E2:2 | E2:2 E2:2 E3:2 E2:2 G2:2 E2:2 B2:2 E2:2 | C2:2 C2:2 C3:2 C2:2 E2:2 C2:2 G2:2 C2:2 | D2:2 D2:2 D3:2 D2:2 F#2:2 D2:2 A2:2 D2:2 |
             E2:2 E2:2 E3:2 E2:2 G2:2 E2:2 B2:2 E2:2 | E2:2 E2:2 E3:2 E2:2 G2:2 E2:2 B2:2 E2:2 | C2:2 C2:2 C3:2 C2:2 E2:2 C2:2 G2:2 C2:2 | B1:2 B1:2 B2:2 B1:2 D#2:2 B1:2 F#2:2 B1:2",
            "k:2 h:2 s:2 h:2 k:2 k:2 s:2 h:2",
        ],
    },
    SongDef {
        song: Song::Boss,
        bpm: 160.0,
        looping: true,
        chans: [
            "G5:2 Ab5:2 G5:2 F5:2 Eb5:2 F5:2 G5:4 | G5:2 Ab5:2 Bb5:2 Ab5:2 G5:8 | C6:2 B5:2 C6:2 G5:2 Ab5:2 F5:2 G5:4 | Eb5:2 D5:2 C5:2 D5:2 B4:8",
            "Eb4:16 | F4:16 | Eb4:16 | D4:16",
            "C2 C3 C2 C3 C2 C3 C2 C3 C2 C3 C2 C3 C2 C3 C2 C3 | Db2 Db3 Db2 Db3 Db2 Db3 Db2 Db3 Db2 Db3 Db2 Db3 Db2 Db3 Db2 Db3 |
             C2 C3 C2 C3 C2 C3 C2 C3 C2 C3 C2 C3 C2 C3 C2 C3 | B1 B2 B1 B2 B1 B2 B1 B2 G1 G2 G1 G2 G1 G2 G1 G2",
            "k:2 s:2 k:2 s:2 k:2 s:2 k k s:2",
        ],
    },
    SongDef {
        song: Song::Comet,
        bpm: 168.0,
        looping: true,
        chans: [
            "F5 A5 C6 A5 F5 A5 C6 A5 G5 Bb5 D6 Bb5 G5 Bb5 D6 Bb5 | A5 C6 F6 C6 A5 C6 F6 C6 G5 C6 E6 C6 G5 C6 E6 C6",
            "-:32",
            "F2:2 F3:2 F2:2 F3:2 G2:2 G3:2 G2:2 G3:2 | A2:2 A3:2 A2:2 A3:2 C3:2 C4:2 C3:2 C4:2",
            "k:2 h:2 s:2 h:2",
        ],
    },
    SongDef {
        song: Song::Clear,
        bpm: 140.0,
        looping: false,
        chans: [
            "C5:2 E5:2 G5:2 C6:4 G5:2 C6:8",
            "E4:2 G4:2 C5:2 E5:4 C5:2 E5:8",
            "C3:4 G3:4 C4:12",
            "k:2 k:2 k:2 s:4 k:2 s:8",
        ],
    },
    SongDef {
        song: Song::WorldClear,
        bpm: 130.0,
        looping: false,
        chans: [
            "G4:2 C5:2 E5:2 G5:4 E5:2 G5:2 C6:8 D6:2 C6:2 B5:2 C6:12",
            "E4:2 G4:2 C5:2 E5:4 C5:2 E5:2 G5:8 F5:2 E5:2 D5:2 E5:12",
            "C3:8 E3:4 G3:4 F3:4 G3:4 C3:12 -:4",
            "k:4 s:4 k:4 s:4 k:4 s:4 k:4 s:12",
        ],
    },
    SongDef {
        song: Song::Death,
        bpm: 120.0,
        looping: false,
        chans: [
            "E5:2 D#5:2 D5:2 C#5:2 C5:8 -:2 G4:2 C4:8",
            "-:28",
            "C3:8 -:8 G2:4 C2:8",
            "-:28",
        ],
    },
    SongDef {
        song: Song::GameOver,
        bpm: 90.0,
        looping: false,
        chans: ["A4:4 E4:4 C4:4 B3:4 A3:16", "C4:4 C4:4 A3:4 G#3:4 E3:16", "A2:16 E2:16", "-:32"],
    },
    SongDef {
        song: Song::Ending,
        bpm: 100.0,
        looping: true,
        chans: [
            "G5:4 E5:2 D5:2 C5:4 E5:4 | D5:4 C5:2 A4:2 G4:8 | A4:4 C5:2 D5:2 E5:4 G5:4 | F5:4 E5:2 D5:2 E5:8 |
             G5:4 A5:2 G5:2 E5:4 C5:4 | D5:4 E5:2 D5:2 C5:4 A4:4 | F5:4 E5:4 D5:4 B4:4 | C5:16",
            "E4:8 C4:8 | F4:8 B3:8 | C4:8 E4:8 | A3:8 G3:8 | E4:8 C4:8 | F4:8 A3:8 | A3:8 G3:8 | E3:16",
            "C3:4 G3:4 C3:4 G3:4 | F2:4 C3:4 G2:4 D3:4 | A2:4 E3:4 C3:4 G3:4 | D3:4 A3:4 G2:4 D3:4 |
             C3:4 G3:4 A2:4 E3:4 | F2:4 C3:4 F2:4 C3:4 | D3:4 A2:4 G2:4 D3:4 | C3:8 G2:4 C3:4",
            "k:4 h:4 h:4 h:4",
        ],
    },
];

/// One parsed note: MIDI number (or drum 1 kick, 2 snare, 3 hat), 0 for rest.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Note {
    pub n: u8,
    pub len: u16,
}

pub fn parse_channel(src: &str, drums: bool) -> Result<Vec<Note>, String> {
    let mut out = Vec::new();
    for tok in src.split_whitespace() {
        if tok == "|" {
            continue;
        }
        let (name, len) = match tok.split_once(':') {
            Some((a, b)) => (a, b.parse::<u16>().map_err(|_| format!("bad length in {tok}"))?),
            None => (tok, 1),
        };
        let n = if name == "-" {
            0
        } else if drums {
            match name {
                "k" => 1,
                "s" => 2,
                "h" => 3,
                _ => return Err(format!("unknown drum {name}")),
            }
        } else {
            midi(name).ok_or(format!("bad note {name}"))?
        };
        out.push(Note { n, len });
    }
    Ok(out)
}

fn midi(name: &str) -> Option<u8> {
    let mut chars = name.chars();
    let letter = chars.next()?;
    let base = match letter {
        'C' => 0,
        'D' => 2,
        'E' => 4,
        'F' => 5,
        'G' => 7,
        'A' => 9,
        'B' => 11,
        _ => return None,
    };
    let rest: String = chars.collect();
    let (acc, oct) = if let Some(r) = rest.strip_prefix('#') {
        (1, r)
    } else if let Some(r) = rest.strip_prefix('b') {
        (-1, r)
    } else {
        (0, rest.as_str())
    };
    let oct: i32 = oct.parse().ok()?;
    let n = (oct + 1) * 12 + base + acc;
    u8::try_from(n).ok()
}

pub fn def(song: Song) -> &'static SongDef {
    SONGS.iter().find(|s| s.song == song).expect("every song is defined")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn songs_parse_and_line_up() {
        for s in SONGS {
            let lens: Vec<u32> = s
                .chans
                .iter()
                .enumerate()
                .map(|(i, c)| {
                    let notes = parse_channel(c, i == 3).unwrap_or_else(|e| panic!("{:?}: {e}", s.song));
                    notes.iter().map(|n| n.len as u32).sum()
                })
                .collect();
            let longest = *lens.iter().max().unwrap();
            for (i, l) in lens.iter().enumerate() {
                assert!(
                    *l > 0 && longest.is_multiple_of(*l),
                    "{:?} channel {i} is {l} steps, longest {longest}",
                    s.song
                );
            }
        }
        assert_eq!(midi("A4"), Some(69));
        assert_eq!(midi("C#5"), Some(73));
        assert_eq!(midi("Bb1"), Some(34));
    }
}
