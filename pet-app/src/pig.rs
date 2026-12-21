//! The pink pig's art: big head, floppy ears, snout, four trotters and a curly tail.
use super::{Eyes, Frame, Legs, GH, GW, Y0};

/// The face in the 1× sprite, for the tray icon: left, top, side.
pub const FACE: (i32, i32, i32) = (9, 11, 21);

pub fn colour(c: u8) -> Option<[u8; 4]> {
    let rgb = match c {
        b'K' => 0x2b1420,
        b'P' => 0xffa9c4, // skin
        b'p' => 0xb84a72, // outline
        b'D' => 0xf286a8, // shade, far legs
        b'L' => 0xffd0de, // highlight
        b'N' => 0xff7fa6, // snout, inner ear
        b'C' => 0xff6b8f, // cheeks
        b'b' => 0x7a3450, // hooves
        b'W' => 0xffffff,
        b'Y' => 0xffd257, // flower heart
        b'S' => 0xd9a566, // rope
        _ => return None,
    };
    Some([(rgb & 0xff) as u8, (rgb >> 8 & 0xff) as u8, (rgb >> 16) as u8, 255])
}

const HEAD: [&str; 18] = [
    "..ppp...........ppp..",
    ".pPPPp.........pPPPp.",
    ".pPNPPpppppppppPPNPp.",
    ".pPNNPPPPPPPPPPPNNPp.",
    ".pPNPPPPPPPPPPPPPNPp.",
    "..pPPLLPPPPPPPPPPPp..",
    ".pPPLLPPPPPPPPPPPPPp.",
    ".pPPPPPPPPPPPPPPPPPp.",
    "pPPPPPPPPPPPPPPPPPPPp",
    "pPPPPPPPPPPPPPPPPPPPp",
    "pPPPPPPPppppppPPPPPPp",
    "pPPPPPPPPPPPPPPPPPPPp",
    "pPCCCPPPPPPPPPPPCCCPp",
    "pPCCCPPPPPPPPPPPCCCPp",
    ".pPPPPPPPPPPPPPPPPPp.",
    ".pPPPPPPPPPPPPPPPPPp.",
    "..ppPPPPPPPPPPPPPpp..",
    "....ppppppppppppp....",
];
const SNOUT: [&str; 6] = [
    "..ppppp..",
    ".pNLLNNp.",
    "pNKNNNKNp",
    "pNKNNNKNp",
    ".pNNNNNp.",
    "..ppppp..",
];
const BODY: [&str; 9] = [
    "..pPPPPPPPPPPPPPp..",
    ".pPPPPPPPPPPPPPPPp.",
    "pPPPPPPPPPPPPPPPPPp",
    "pPPPPLLLLLLLLLPPPPp",
    "pPPPLLLLLLLLLLLPPPp",
    "pPPPLLLLLLLLLLLPPPp",
    "pDPPPLLLLLLLLLPPPDp",
    ".pDDPPPPPPPPPPPDDp.",
    "..ppppppppppppppp..",
];
const TAIL: [&str; 5] = [
    ".pp..",
    "p..p.",
    "..pp.",
    "pp..p",
    "..pp.",
];
/// A trotter: skin on top, hoof below.
const LEG: [&str; 5] = ["pPPPp", "pPPPp", "pPPPp", "pbbbp", ".bbb."];
const FAR: [&str; 5] = ["pDDp", "pDDp", "pDDp", "pbbp", ".bb."];
/// A leg flopped out sideways, hoof on the left.
const FLOP: [&str; 4] = [".bbppppp", "bbbPPPPP", "bbbPPPPP", ".bbppppp"];
/// A front leg held up, hoof at the top.
const RAISED: [&str; 6] = [".bbb.", "pbbbp", "pPPPp", "pPPPp", ".pPPp", "..pPp"];

/// Left eye, 5 wide, and the head row it starts on. '.' keeps the skin.
fn eye(e: Eyes) -> (i32, &'static [&'static str]) {
    match e {
        Eyes::Open => (7, &[".KKK.", "KWWKK", "KWKKK", "KKKWK", ".KKK."]),
        Eyes::Blink => (9, &["K...K", ".KKK."]),
        Eyes::Squint => (8, &["KKKKK", "KWKKK", ".KKK."]),
        Eyes::Happy => (8, &[".KKK.", "K...K"]),
        Eyes::Sad => (6, &["...KK", ".KK..", ".KKK.", "KWWKK", "KWKKK", ".KKK."]),
        Eyes::Wide => (6, &[".KKK.", "KWWWK", "WWKWW", "WWKWW", "KWWWK", ".KKK."]),
    }
}

/// A flower that turns over the head while it thinks.
const SPIN: [[&str; 5]; 3] = [
    ["..W..", ".WWW.", "WWYWW", ".WWW.", "..W.."],
    ["WW.WW", "WWWWW", ".WYW.", "WWWWW", "WW.WW"],
    [".W.W.", "WWWWW", ".WYW.", "WWWWW", ".W.W."],
];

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
    let r = f.rig as i32 + Y0;
    let (bx, by) = (f.body.0 as i32, f.body.1 as i32 + r);
    if f.thread {
        stamp(&["S"; 14], 19, f.rig as i32, false);
    }
    if let Some(i) = f.spin {
        stamp(&SPIN[i as usize % 3], 17, Y0 - 6, false);
    }
    // legs from the left: far, near, near, far; a lifted one is two pixels up
    let up = |on: bool| if on { 2 } else { 0 };
    let (a, b) = (up(f.legs == Legs::WalkA), up(f.legs == Legs::WalkB));
    let wag = if a > 0 { 1 } else { 0 };
    stamp(&TAIL, 29 + bx, 12 + by - wag, false);
    match f.legs {
        Legs::Splay => {
            stamp(&FLOP, 3, 20 + r, false);
            stamp(&FLOP, 28, 20 + r, true);
        }
        Legs::Up => {
            stamp(&FAR, 13, 20 + r, false);
            stamp(&FAR, 22, 20 + r, true);
        }
        _ => {
            stamp(&FAR, 10, 20 + r - b, false);
            stamp(&FAR, 25, 20 + r - a, true);
        }
    }
    stamp(&BODY, 10 + bx, 14 + by, false);
    if !matches!(f.legs, Legs::Splay | Legs::Up) {
        if f.legs != Legs::TapA {
            stamp(&LEG, 13, 20 + r - a, false);
        }
        if f.legs != Legs::TapB {
            stamp(&LEG, 21, 20 + r - b, true);
        }
    }
    stamp(&HEAD, 9 + bx, 1 + by, false);
    let (row, rows) = eye(f.eyes);
    let (lx, ly) = (f.look.0 as i32, f.look.1 as i32);
    stamp(rows, 12 + bx + lx, 1 + row + by + ly, false);
    stamp(rows, 22 + bx + lx, 1 + row + by + ly, matches!(f.eyes, Eyes::Sad));
    stamp(&SNOUT, 15 + bx + lx, 11 + by, false);
    if matches!(f.legs, Legs::TapA | Legs::Up) {
        stamp(&RAISED, 6, 12 + r, false);
    }
    if matches!(f.legs, Legs::TapB | Legs::Up) {
        stamp(&RAISED, 28, 12 + r, true);
    }
    g
}
