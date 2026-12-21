//! The white rabbit's art, white and pastel pink with an icy diamond: long ears, pastel cheeks, lashes, a diamond necklace, a carrot, and an eye for every mood.
//! 'W' is only used in eyes; fur is 'F'. Effects (hearts, stars, sound rays) use the free pixels beside the body.
use super::{Act, Eyes, Frame, Legs, GH, GW, Y0};

/// The face in the 1× sprite, for the tray icon: left, top, side.
pub const FACE: (i32, i32, i32) = (9, 4, 21);

pub fn colour(c: u8) -> Option<[u8; 4]> {
    let rgb = match c {
        b'K' => 0x6e2f4c, // lashes, pupils
        b'E' => 0xd9628f, // iris
        b'e' => 0xffaecb, // iris, lit from below
        b'W' => 0xffffff,
        b'F' => 0xfffdfd, // fur
        b'w' => 0xffe4ec, // fur in shade
        b'o' | b'b' => 0xe591ad, // outline; 'b' under the feet
        b'n' => 0xffc3d5, // inner ear
        b'C' => 0xffbccd, // cheeks
        b'c' => 0xff94b0, // cheeks, blushing
        b'p' => 0xf7799b, // nose, mouth
        b'm' => 0xc2587f,
        b'H' => 0xff6b98,
        b'h' => 0xffd0df,
        b'Y' => 0xffcb5c, // stars
        b'y' => 0xfff4c4,
        b'G' => 0xe8a98f, // chain, rose gold
        b'D' => 0x8fe6ff, // diamond
        b'd' => 0x3f9fe0,
        b'L' => 0xf4feff, // its light
        b'R' => 0xff8b3d, // carrot
        b'r' => 0xd8602a,
        b'V' => 0x57b85c,
        b'T' => 0x6cc4ff, // tears
        b'Z' => 0xff8fb0, // a rumbling belly
        _ => return None,
    };
    Some([(rgb & 0xff) as u8, (rgb >> 8 & 0xff) as u8, (rgb >> 16) as u8, 255])
}

const HEAD: [&str; 13] = [
    "....ooooooooooo....",
    "..ooFFFFFFFFFFFoo..",
    ".oFFFFFFFFFFFFFFFo.",
    ".oFFFFFFFFFFFFFFFo.",
    "oFFFFFFFFFFFFFFFFFo",
    "oFFFFFFFFFFFFFFFFFo",
    "oFFFFFFFFFFFFFFFFFo",
    "oFFFFFFFFFFFFFFFFFo",
    "oFFFFFFFFFFFFFFFFFo",
    "oFFFFFFFFFFFFFFFFFo",
    ".oFFFFFFFFFFFFFFFo.",
    ".owFFFFFFFFFFFFFwo.",
    "..ooowwwwwwwwwooo..",
];
const EAR: [&str; 11] = [".ooo.", "oFFFo", "oFnFo", "oFnFo", "oFnFo", "oFnFo", "oFnFo", "oFnFo", "oFnFo", "oFnFo", "oFnFo"];
/// Folded over at the tip, the everyday look of the right ear.
const FOLD: [&str; 8] = [".oooo...", "oFFFFoo.", "oFFFFFFo", "oFnFonFo", "oFnFonFo", "oFnFoFo.", "oFnFo.o.", "oFnFo..."];
/// Hanging beside the face when it pleads.
const DROOP: [&str; 12] = ["..ooo", ".oFFF", "oFFFF", "oFnFo", "oFnFo", "oFnFo", "oFnFo", "oFnFo", "oFnFo", "oFnFo", "oFFFo", ".ooo."];
const BODY: [&str; 9] = [
    "..oFFFFFFFo..",
    ".oFFFFFFFFFo.",
    ".oFFFFFFFFFo.",
    "oFFFFFFFFFFFo",
    "oFFFFFFFFFFFo",
    "oFFFFFFFFFFFo",
    "owFFFFFFFFFwo",
    ".owwFFFFFwwo.",
    "..ooooooooo..",
];
const TAIL: [&str; 4] = [".oo.", "oFFo", "oFwo", ".oo."];
const FOOT: [&str; 3] = [".ooo.", "oFFFo", "bbbbb"];
/// Stretched out behind in a leap.
const KICK: [&str; 4] = [".oo.", "oFFo", "oFFo", ".bb."];
const PAW: [&str; 4] = [".oo.", "oFFo", "oFFo", ".oo."];
const CHAIN: [&str; 3] = ["GG.....GG", ".GG...GG.", "...G.G..."];
const GEM: [&str; 4] = [".DDD.", "DLDDd", ".DDd.", "..d.."];
const CARROT: [&str; 8] = [
    "RR.......",
    "RRRR.....",
    ".RrRR....",
    ".RRRRR...",
    "..RRrRRV.",
    "...RRRVV.",
    "....RVVVV",
    ".....V.V.",
];
const HEART: [&str; 5] = [".H.H.", "HhHHH", "HHHHH", ".HHH.", "..H.."];
const TINY_HEART: [&str; 3] = ["H.H", "HHH", ".H."];
const STAR: [&str; 5] = ["..Y..", ".YyY.", "YyyyY", ".YyY.", "..Y.."];
const TINY_STAR: [&str; 3] = [".Y.", "YyY", ".Y."];
const GLINT: [&str; 3] = [".d.", "dLd", ".d."];
const BIG_GLINT: [&str; 7] = ["...d...", "...D...", "..DLD..", "dDLLLDd", "..DLD..", "...D...", "...d..."];

/// Left eye, 6 wide with the lash on its outer side; the right eye is its mirror.
const OPEN: &[&str] = &["..KKK.", "KKWWKK", ".KWKKK", "KKKKEK", ".KEeWK", "..KKK."];
const BLINK: &[&str] = &["K.....", ".K...K", "K.KKK."];
const HALF: &[&str] = &["KKKKKK", ".KWEKK", "KKeeEK", "..KKK."]; // cool, half closed
const HAPPY: &[&str] = &["..KKK.", ".K...K", "K....."];
const WIDE: &[&str] = &["..KKK.", ".KWWWK", "KKWKWK", ".KWKWK", ".KWWWK", "..KKK."];
/// Big wet eyes looking up, for asking nicely.
const PLEAD: &[&str] = &["..KKK.", ".KKWWK", "KKKWWK", ".KWKKK", "KKKKEK", ".KeWeK", "..KKK."];
const SHINY: &[&str] = &["..KKK.", "KKWWKK", ".KWWKK", "KKKKKK", ".KKEWK", "KKEeeK", "..KKK."];
const HEARTS: &[&str] = &[".HH.HH", "HhhHHH", "HhHHHH", "HHHHHH", ".HHHH.", "..HH.."];
const STARS: &[&str] = &["..KKK.", ".KKYKK", "KKYYYK", ".YYyYY", "KKYYYK", ".KYKYK", "..KKK."];
const SHY: &[&str] = &[".KK...", "...KK.", ".....K", "...KK.", ".KK..."]; // squeezed shut

/// A palette grid of the frame, GW × GH, one byte per sprite pixel ('.' = empty).
pub fn grid(f: Frame) -> Vec<u8> {
    let mut g = vec![b'.'; (GW * GH) as usize];
    let mut stamp = |rows: &[&str], ox: i32, oy: i32, mirror: bool| {
        for (y, row) in (oy..).zip(rows) {
            let w = row.len() as i32;
            for (x, c) in (0..).zip(row.bytes()) {
                let x = ox + if mirror { w - 1 - x } else { x };
                if (0..GW).contains(&x) && (0..GH).contains(&y) && c != b'.' {
                    g[(y * GW + x) as usize] = c;
                }
            }
        }
    };
    let (k, act) = (f.tick as i32, f.act);
    let r = f.rig as i32 + Y0;
    // a hungry belly shakes, a happy one sways
    let sway = match act {
        Act::Hungry => (k % 2) * 2 - 1,
        Act::Love | Act::Plead | Act::Shy => ((k / 2) % 4 == 1) as i32 - ((k / 2) % 4 == 3) as i32,
        _ => 0,
    };
    let (bx, by) = (f.body.0 as i32, f.body.1 as i32 + r);
    let hx = bx + if act == Act::Hungry { 0 } else { sway };
    if f.thread {
        stamp(&["n"; 6], 19, f.rig as i32, false);
    }
    // ears: up when lively, one folded every day, both down when it pleads; the wind presses them in a leap
    let leap = f.legs == Legs::WalkB;
    let droop = matches!(act, Act::Plead | Act::Hungry) || f.eyes == Eyes::Sad;
    if !droop {
        let up = matches!(act, Act::Star | Act::Love | Act::Shiny) || matches!(f.eyes, Eyes::Happy | Eyes::Wide) || leap;
        let twitch = (act == Act::None && f.tick == 3) as i32;
        let back = if leap && f.tick == 0 { 3 } else { 0 }; // pressed down by the wind on the way up
        stamp(&EAR, 12 + hx - twitch, by - 6 + twitch + back, false);
        if up {
            stamp(&EAR, 22 + hx, by - 6 + back, true);
        } else {
            stamp(&FOLD, 22 + hx, by - 3, false);
        }
    }
    stamp(&TAIL, 25 + bx, 19 + by, false);
    // feet
    match f.legs {
        Legs::WalkB => {
            stamp(&KICK, 12 + bx, 22 + r, false);
            stamp(&KICK, 23 + bx, 22 + r, true);
        }
        Legs::Up => {
            stamp(&KICK, 14, 22 + r, false);
            stamp(&KICK, 21, 22 + r, true);
        }
        Legs::Splay => {
            stamp(&FOOT, 10, 21 + r, false);
            stamp(&FOOT, 24, 21 + r, false);
        }
        _ => {}
    }
    stamp(&BODY, 13 + bx + if act == Act::Hungry { sway } else { 0 }, 15 + by, false);
    if matches!(f.legs, Legs::Stand | Legs::WalkA | Legs::TapA | Legs::TapB) {
        stamp(&FOOT, 13, 22 + r, false);
        stamp(&FOOT, 21, 22 + r, false);
    }
    stamp(&HEAD, 10 + hx, 3 + by, false);
    if droop {
        stamp(&DROOP, 6 + hx, 4 + by, false);
        stamp(&DROOP, 28 + hx, 4 + by, true);
    }
    // face
    let (lx, ly) = (f.look.0 as i32, f.look.1 as i32);
    let eyes: (i32, &[&str], &[&str]) = match (act, f.eyes) {
        (Act::Love, _) => (6, HEARTS, HEARTS),
        (Act::Star, _) => (6, STARS, STARS),
        (Act::Shiny, _) => (6, SHINY, SHINY),
        (Act::Plead, _) => (6, PLEAD, PLEAD),
        (Act::Hungry, _) | (_, Eyes::Sad) => (6, PLEAD, PLEAD),
        (Act::Shy, _) => (7, SHY, SHY),
        (Act::Wink, _) => (6, OPEN, HAPPY),
        (Act::Carrot, _) => if k % 4 < 2 { (7, HAPPY, HAPPY) } else { (6, SHINY, SHINY) },
        (_, Eyes::Open) => (6, OPEN, OPEN),
        (_, Eyes::Blink) => (9, BLINK, BLINK),
        (_, Eyes::Squint) => (8, HALF, HALF),
        (_, Eyes::Happy) => (7, HAPPY, HAPPY),
        (_, Eyes::Wide) => (6, WIDE, WIDE),
    };
    let blush = !matches!(act, Act::None | Act::Hungry | Act::Carrot);
    let cheek: &[&str] = if blush { &["cCc", "CcC"] } else { &["CCC", "CCC"] };
    stamp(cheek, 11 + hx, 12 + by, false);
    stamp(cheek, 25 + hx, 12 + by, false);
    let right = if act == Act::Wink { eyes.0 + 2 } else { eyes.0 };
    stamp(eyes.1, 12 + hx + lx, eyes.0 + by + ly, false);
    stamp(eyes.2, 21 + hx + lx, right + by + ly, true);
    if droop {
        // worried brows
        stamp(&["..oo", "oo.."], 13 + hx, 3 + by, false);
        stamp(&["..oo", "oo.."], 22 + hx, 3 + by, true);
    }
    let mouth: &[&str] = match act {
        Act::Star | Act::Love => &[".ppp.", ".mmm.", ".HHH.", "..H.."],
        Act::Hungry => &[".ppp.", "..m..", ".mHm.", "..m.."],
        Act::Plead => &[".ppp.", ".....", ".mmm."],
        Act::Carrot if k % 2 == 0 => &[".ppp.", "..m..", ".HHH."],
        _ if f.eyes == Eyes::Sad => &[".ppp.", "..m..", ".m.m."],
        _ => &[".ppp.", "m...m", ".mmm."],
    };
    stamp(mouth, 17 + hx, 12 + by, false);
    if f.eyes == Eyes::Sad {
        stamp(&["T", "T"], 14 + hx, 13 + by, false);
        stamp(&["T", "T"], 24 + hx, 13 + by, false);
    }
    // necklace
    stamp(&CHAIN, 15 + bx, 16 + by, false);
    stamp(&GEM, 17 + bx, 18 + by, false);
    // paws and what they hold
    let mut paws = |a: (i32, i32), b: (i32, i32), y0: i32| {
        stamp(&PAW, a.0 + bx, a.1 + y0, false);
        stamp(&PAW, b.0 + bx, b.1 + y0, true);
    };
    match (act, f.legs) {
        (Act::Plead, _) => paws((15 + sway, 15), (20 + sway, 15), by), // together under the chin
        (Act::Love | Act::Shiny | Act::Shy, _) => paws((9 + sway, 12), (26 + sway, 12), by), // on the cheeks
        (Act::Hungry, _) => paws((14 + sway, 20), (21 + sway, 20), by), // on the belly
        (Act::Carrot, _) => paws((12, 18), (22, 17), by),
        (Act::Wink, _) => paws((12, 18), (27, 9), by), // a little wave
        (Act::Star, _) | (_, Legs::Up) => paws((8, 13), (27, 13), by),
        (_, Legs::TapA) => paws((14, 14), (23, 18), by),
        (_, Legs::TapB) => paws((12, 18), (21, 14), by),
        (_, Legs::WalkB) => paws((11, 15), (24, 15), by),
        (_, Legs::WalkA) => paws((12, 20), (23, 20), by),
        (_, Legs::Splay) => paws((12, 19), (23, 19), by),
        _ => paws((12, 18), (23, 18), by),
    }
    // effects
    let float = |k: i32, from: i32| from - k % 8;
    match act {
        Act::None => {
            match f.tick {
                1 => stamp(&GLINT, 20 + bx, 17 + by, false),
                2 => stamp(&BIG_GLINT, 18 + bx, 15 + by, false),
                _ => {}
            }
            if let Some(i) = f.spin {
                // it dreams of a carrot
                stamp(&[".oo", "oFo", ".o."], 28, 4 + r, false);
                stamp(&["..ooooo..", ".oFFFVFVo", "oFFFFRVFo", "oFFFRRFFo", "oFFRrFFFo", "oFFFFFFFo", ".oFFFFFo.", "..ooooo.."], 30, -4 + r - i as i32 % 3, false);
            }
            if f.eyes == Eyes::Happy && f.rig < 0 {
                stamp(&TINY_STAR, 4, 8 + r, false);
                stamp(&TINY_STAR, 32, 5 + r, false);
            }
        }
        Act::Hungry => {
            // the belly sounds: arcs running outward
            for (i, (x, h)) in [(10, 3), (7, 5), (4, 7)].into_iter().enumerate() {
                if i as i32 <= k % 4 {
                    let bend = if h > 3 { 2 } else { 1 };
                    let rows: Vec<&str> = (0..h).map(|j| if j >= bend && h - 1 - j >= bend { "ZZ.." } else if j == 0 || j == h - 1 { "..ZZ" } else { ".ZZ." }).collect();
                    stamp(&rows, x - 2, 20 - h / 2 + r, false);
                    stamp(&rows, 38 - x - 1, 20 - h / 2 + r, true);
                }
            }
        }
        Act::Carrot => {
            let eaten = (k / 4 % 2) as usize; // two bites
            stamp(&CARROT[eaten..], 21 + bx, 14 + by + eaten as i32, false);
            stamp(&["oo.", "FFo", "FFo", "oo."], 23 + bx, 17 + by, false);
            if k % 2 == 0 {
                stamp(&["R...", "...r"], 13, 17 + by, false);
            }
        }
        Act::Love => {
            stamp(&HEART, 1, float(k, 14) + r, false);
            stamp(&TINY_HEART, 5, float(k + 4, 8) + r, false);
            stamp(&HEART, 33, float(k + 3, 12) + r, false);
            stamp(&TINY_HEART, 32, float(k + 6, 6) + r, false);
        }
        Act::Star => {
            for (i, (x, y)) in [(1, 3), (33, 1), (3, 17), (32, 16)].into_iter().enumerate() {
                if (k + i as i32) % 3 != 0 {
                    stamp(&STAR, x, y + r, false);
                } else {
                    stamp(&TINY_STAR, x + 1, y + 1 + r, false);
                }
            }
        }
        Act::Shiny => {
            stamp(if k % 4 < 2 { &STAR } else { &["", "", "..y"] }, 2, 4 + r, false);
            stamp(if k % 4 >= 2 { &STAR } else { &["", "", "..y"] }, 32, 6 + r, false);
            stamp(&TINY_HEART, 33, 16 + r - k % 4, false);
        }
        Act::Wink => {
            if k % 4 < 3 {
                stamp(&BIG_GLINT, 18 + bx, 15 + by, false);
            }
            stamp(&HEART, 32, 4 + r - k % 8 / 2, false);
        }
        Act::Plead => stamp(&TINY_HEART, 33, float(k, 12) + r, false),
        Act::Shy => {
            for x in [5, 32] {
                stamp(&["..c.", ".c..", "..c.", ".c.."], x, 5 + r - k % 2, k % 4 < 2);
            }
        }
    }
    g
}
