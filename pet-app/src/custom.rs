//! What the user changed on one pet: its colour and its own sentence. Plain data, shared by Windows and macOS.

/// The colour slider has this many stops around the colour wheel; 0 is the pet's own colour.
pub const HUES: u8 = 36;
pub const MAX_WORDS: usize = 60;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Custom {
    pub hue: u8,
    pub words: String, // said instead of the pet's own lines; empty = those lines
}

/// One line of text, without control characters, at most MAX_WORDS long.
pub fn clean(s: &str) -> String {
    let s: String = s.chars().map(|c| if c.is_control() { ' ' } else { c }).collect();
    s.trim().chars().take(MAX_WORDS).collect()
}

/// The slider moved by `by` stops; past an end it comes back at the other, as on a wheel.
pub fn turn(hue: u8, by: i32) -> u8 {
    (hue as i32 + by).rem_euclid(HUES as i32) as u8
}

/// One line per pet: the hue, a tab, the sentence.
pub fn save<'a>(all: impl Iterator<Item = &'a Custom>) -> String {
    all.map(|c| format!("{}\t{}\n", c.hue, clean(&c.words))).collect()
}

pub fn load(text: &str) -> Vec<Custom> {
    text.lines()
        .filter_map(|l| {
            let (hue, words) = l.split_once('\t')?;
            Some(Custom { hue: hue.trim().parse::<u8>().ok()?.min(HUES - 1), words: clean(words) })
        })
        .collect()
}

/// A BGRA colour turned `hue` stops around the wheel; its lightness and strength stay, so pastel stays pastel.
pub fn tint([b, g, r, a]: [u8; 4], hue: u8) -> [u8; 4] {
    let (hi, lo) = (r.max(g).max(b) as f32, r.min(g).min(b) as f32);
    let d = hi - lo;
    if hue == 0 || d == 0.0 {
        return [b, g, r, a];
    }
    let (rf, gf, bf) = (r as f32, g as f32, b as f32);
    let at = if hi == rf { (gf - bf) / d } else if hi == gf { 2.0 + (bf - rf) / d } else { 4.0 + (rf - gf) / d };
    let at = at + 6.0 * hue as f32 / HUES as f32;
    let part = |n: f32| {
        let k = (n + at).rem_euclid(6.0);
        (hi - d * k.min(4.0 - k).clamp(0.0, 1.0)).round() as u8
    };
    [part(1.0), part(3.0), part(5.0), a]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_full_turn_passes_every_primary_and_comes_back() {
        let red = [0, 0, 255, 255];
        assert_eq!(tint(red, 0), red);
        assert_eq!(tint(red, 12), [0, 255, 0, 255], "a third of the wheel: green");
        assert_eq!(tint(red, 24), [255, 0, 0, 255], "two thirds: blue");
        assert_eq!(tint([9, 9, 9, 255], 7), [9, 9, 9, 255], "grey has no hue");
        let pink = [0xad, 0x91, 0xe5, 255];
        for h in 0..HUES {
            let c = tint(pink, h);
            assert_eq!((c[..3].iter().max(), c[..3].iter().min()), (Some(&0xe5), Some(&0x91)), "stays pastel at {h}");
        }
        assert_eq!((turn(35, 1), turn(0, -1), turn(5, 2)), (0, 35, 7));
    }

    #[test]
    fn pets_are_saved_and_loaded_and_bad_lines_are_skipped() {
        let all = vec![Custom::default(), Custom { hue: 20, words: "Nhớ uống nước nha!".into() }];
        assert_eq!(load(&save(all.iter())), all);
        assert_eq!(load("x\ty\nrác\n99\ta\tb\n"), vec![Custom { hue: 35, words: "a b".into() }]);
        assert_eq!(clean(&format!("  hai\r\ndòng {}", "á".repeat(99))).chars().count(), MAX_WORDS);
    }
}
