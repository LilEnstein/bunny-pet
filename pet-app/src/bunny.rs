//! The white rabbit's art, white and pastel pink with a small white diamond, drawn twice as fine as the other pets (`FINE`).
//! Soft parts (head, ears, body, paws) are shapes that get their outline and shading from `Art::shape`;
//! small sharp things (jewel, hearts, closed eyes) are stamps. 'W' is only used in eyes.
use super::{Act, Eyes, Frame, Legs, GH, GW};

/// Grid pixels per sprite pixel.
pub const FINE: i32 = 2;
const W: i32 = GW * FINE;
const H: i32 = GH * FINE;
/// The face in the grid, for the tray icon: left, top, side.
pub const FACE: (i32, i32, i32) = (17, 9, 44);

pub fn colour(c: u8) -> Option<[u8; 4]> {
    let rgb = match c {
        b'K' => 0x54203c, // lashes, pupils
        b'I' => 0x94305f, // iris, from the lid down
        b'E' => 0xd95a8c,
        b'e' => 0xff9fc2,
        b'i' => 0xffd3e2,
        b'W' | b'F' => 0xffffff, // fur, from the light into the shade
        b'f' => 0xfff1f5,
        b'w' => 0xffe0e9,
        b'v' => 0xf6c6d6,
        b'o' => 0xe28fab, // outline, lit and in shade; 'b' under the feet
        b'O' | b'b' => 0xc7688b,
        b'n' => 0xffcbda, // inner ear
        b'N' => 0xf9a9c1,
        b'C' => 0xffbccd, // cheeks
        b'c' => 0xff9db8,
        b'p' => 0xf0668d, // nose
        b'm' => 0xa8476c, // mouth
        b't' => 0xff8fa6,
        b'H' => 0xff5f8f, // hearts
        b'h' => 0xffd5e2,
        b'j' => 0xd63a6c,
        b'Y' => 0xffc64f, // stars
        b'y' => 0xfff3c0,
        b'u' => 0xe58f22,
        b'G' => 0xd1957c, // chain, rose gold
        b'g' => 0xffd8bd,
        b'a' => 0x9398bf, // diamond: white, so its edges are silver
        b'd' => 0xc3c8e6,
        b'D' => 0xe4e8fa,
        b'q' => 0xffdcec, // a fleck of fire
        b'L' => 0xffffff, // its light
        b'R' => 0xff9440, // carrot
        b'r' => 0xd4602a,
        b'A' => 0xffbd80,
        b'V' => 0x63c267,
        b'U' => 0x3b8a4b,
        b'T' => 0x63bcff, // tears
        b'Z' => 0xff8fb0, // a rumbling belly
        b'x' => 0x5a2f49, // phone: frame, case, screen
        b'P' => 0xffb3ca,
        b'S' => 0xfff6f9,
        b's' => 0xe9dbe4,
        b'1' => 0xe5323f, // Spidey, who writes to it
        b'2' => 0xa9182b,
        b'3' => 0x201a2b,
        b'4' => 0xfffffe,
        _ => return None,
    };
    Some([(rgb & 0xff) as u8, (rgb >> 8 & 0xff) as u8, (rgb >> 16) as u8, 255])
}

const GEM: [&str; 6] = ["..GG..", ".dddd.", "dLLqDa", "aDLLda", ".aLda.", "..aa.."];
const HEART: [&str; 8] = [
    ".jj...jj.",
    "jHHj.jHHj",
    "jhhHjHHHj",
    "jhHHHHHHj",
    ".jHHHHHj.",
    "..jHHHj..",
    "...jHj...",
    "....j....",
];
const SMALL_HEART: [&str; 5] = [".H.H.", "HhHHH", "HHHHH", ".HHH.", "..H.."];
const STAR: [&str; 9] = ["....Y....", "....Y....", "...YyY...", "..YyyyY..", "YYyyyyyYY", "..YyyyY..", "...YyY...", "....Y....", "....Y...."];
const SMALL_STAR: [&str; 5] = ["..Y..", "..y..", "YyyyY", "..y..", "..Y.."];
const GLINT: [&str; 3] = [".d.", "dLd", ".d."];
/// The stone at its brightest, with rays all round it.
const BIG_GLINT: [&str; 11] = [
    "..d........d..",
    "...d......d...",
    "..............",
    "..............",
    ".....LLLL.....",
    "ddd..LLLL..ddd",
    "......LL......",
    "..............",
    "...d......d...",
    "..d...dd...d..",
    "......dd......",
];
/// Who sends the hearts.
const SPIDEY: [&str; 10] = [
    "...22222...",
    ".221121122.",
    ".211121112.",
    "23312121332",
    "23443134432",
    "23444344432",
    "21344344312",
    ".213313312.",
    ".221121122.",
    "...22222...",
];
const HEART_EYE: [&str; 10] = [
    "..jjj.jjj..",
    ".jHHHjHHHj.",
    "jHhhHHHHHHj",
    "jHhHHHHHHHj",
    "jHHHHHHHHHj",
    ".jHHHHHHHj.",
    "..jHHHHHj..",
    "...jHHHj...",
    "....jHj....",
    ".....j.....",
];
const STAR_EYE: [&str; 11] = [
    ".....u.....",
    "....uYu....",
    "....uYu....",
    "uuuuYyYuuuu",
    "uYYYyyYYYYu",
    ".uYYyyYYYu.",
    "..uYYYYYu..",
    ".uYYYuYYYu.",
    ".uYYu.uYYu.",
    ".uuu...uuu.",
    ".u.......u.",
];
/// Closed eyes; the lash is on the left, the other eye is the mirror image.
const BLINK: [&str; 6] = ["K.........K", "KK.......KK", ".KKK...KKK.", "K.KKKKKKK..", ".K..K..K...", "K..K..K...."];
const HAPPY: [&str; 6] = ["...KKKKK...", "..KKKKKKK..", ".KKK...KKK.", "KKK.....KKK", "KK.......KK", "K.........K"];
const SHY: [&str; 9] = ["KK.......", "KKKK.....", "..KKKK...", "....KKKK.", "......KKK", "....KKKK.", "..KKKK...", "KKKK.....", "KK......."];

type Spot = (f32, f32);

/// Inside a rounded (n > 2: squarer) ellipse?
fn round(c: Spot, r: Spot, n: f32) -> impl Fn(f32, f32) -> bool {
    move |x, y| {
        let (dx, dy) = (((x - c.0) / r.0).abs(), ((y - c.1) / r.1).abs());
        dx <= 1.0 && dy <= 1.0 && dx.powf(n) + dy.powf(n) <= 1.0 // powf is slow, and most pixels are outside
    }
}
/// Inside a limb: circles along the points (x, y, radius)?
fn limb<const N: usize>(p: [(f32, f32, f32); N]) -> impl Fn(f32, f32) -> bool {
    move |x, y| {
        p.windows(2).any(|w| {
            let (a, b) = (w[0], w[1]);
            let (dx, dy) = (b.0 - a.0, b.1 - a.1);
            let t = (((x - a.0) * dx + (y - a.1) * dy) / (dx * dx + dy * dy).max(1e-6)).clamp(0.0, 1.0);
            let (ex, ey, r) = (x - a.0 - dx * t, y - a.1 - dy * t, a.2 + (b.2 - a.2) * t);
            ex * ex + ey * ey <= r * r
        })
    }
}
/// Fur on a ball: light from the upper left.
fn fur(c: Spot, r: Spot) -> impl Fn(f32, f32) -> u8 {
    move |x, y| {
        let d = ((x - c.0) / r.0 + 0.25).hypot((y - c.1) / r.1 + 0.45); // from the brightest point
        if d > 1.3 { b'v' } else if d > 1.12 { b'w' } else if d > 0.95 { b'f' } else { b'F' }
    }
}

const LINE: (u8, u8) = (b'o', b'O');

struct Art(Vec<u8>);
impl Art {
    fn at(&self, x: i32, y: i32) -> u8 {
        if (0..W).contains(&x) && (0..H).contains(&y) { self.0[(y * W + x) as usize] } else { b'.' }
    }
    fn put(&mut self, x: i32, y: i32, c: u8) {
        if (0..W).contains(&x) && (0..H).contains(&y) && c != b'.' {
            self.0[(y * W + x) as usize] = c;
        }
    }
    fn stamp(&mut self, rows: &[&str], ox: i32, oy: i32, mirror: bool) {
        for (y, row) in (oy..).zip(rows) {
            let w = row.len() as i32;
            for (x, c) in (0..).zip(row.bytes()) {
                self.put(ox + if mirror { w - 1 - x } else { x }, y, c);
            }
        }
    }
    /// Paint every pixel whose centre is inside; `tone` gets the centre.
    fn fill(&mut self, inside: impl Fn(f32, f32) -> bool, tone: impl Fn(f32, f32) -> u8) {
        for y in 0..H {
            for x in 0..W {
                let (fx, fy) = (x as f32 + 0.5, y as f32 + 0.5);
                if inside(fx, fy) {
                    self.put(x, y, tone(fx, fy));
                }
            }
        }
    }
    /// The same with a thin outline, darker underneath: `line` is (lit, shaded).
    fn shape(&mut self, inside: impl Fn(f32, f32) -> bool, line: (u8, u8), tone: impl Fn(f32, f32) -> u8) {
        self.fill(&inside, |x, y| {
            if !inside(x, y + 1.0) || !inside(x + 1.0, y) && !inside(x, y + 2.0) {
                line.1
            } else if !inside(x, y - 1.0) || !inside(x - 1.0, y) || !inside(x + 1.0, y) {
                line.0
            } else {
                tone(x, y)
            }
        });
    }
    /// A small rounded card.
    fn card(&mut self, x: i32, y: i32, w: i32, h: i32, line: u8, fill: u8) {
        for j in 0..h {
            for i in 0..w {
                let (ex, ey) = (i.min(w - 1 - i), j.min(h - 1 - j));
                if ex + ey > 1 {
                    self.put(x + i, y + j, if ex == 0 || ey == 0 || ex + ey == 2 { line } else { fill });
                }
            }
        }
    }
    fn foot(&mut self, x: f32, y: f32, flat: bool) {
        let (c, ix, iy) = ((x, y), x as i32, y as i32);
        if flat {
            let whole = round(c, (6.0, 4.2), 2.4);
            self.shape(|px, py| whole(px, py) && py < y + 3.0, (b'o', b'b'), fur(c, (7.0, 5.5)));
            for dx in [-2, 1] {
                self.stamp(&["v", "v"], ix + dx, iy, false);
            }
        } else {
            // seen from below: the pads
            self.shape(round(c, (4.0, 5.0), 2.2), (b'o', b'b'), fur(c, (5.0, 6.0)));
            self.fill(round((x, y + 1.6), (1.9, 1.5), 2.0), |_, _| b'n');
            for dx in [-2, 0, 2] {
                self.put(ix + dx, iy - 2, b'n');
            }
        }
    }
    /// From the shoulder to the paw; the shoulder end melts into the body.
    fn arm(&mut self, from: Spot, to: Spot) {
        let under = self.0.clone();
        self.shape(limb([(from.0, from.1, 2.6), (to.0, to.1, 3.7)]), LINE, fur(to, (4.5, 4.5)));
        for y in 0..H {
            for x in 0..W {
                let was = under[(y * W + x) as usize];
                let near = (x as f32 + 0.5 - from.0).hypot(y as f32 + 0.5 - from.1) < 3.4;
                if near && b"Ffwv".contains(&was) && b"oO".contains(&self.at(x, y)) {
                    self.put(x, y, was);
                }
            }
        }
        for dx in [-1, 1] {
            self.put(to.0 as i32 + dx, to.1 as i32 + 1, b'v'); // fingers
        }
    }
    fn eye(&mut self, x: i32, y: i32, l: &Look, left: bool) {
        let (cx, cy) = (x as f32 + 0.5, y as f32 + 0.5);
        let (top, out) = (cy - l.r.1, if left { -1 } else { 1 });
        let ball = round((cx, cy), l.r, 2.3);
        let seen = |x: f32, y: f32| ball(x, y) && y > top + l.lid;
        self.fill(seen, |x, y| {
            let v = (y - top) / (2.0 * l.r.1);
            if !seen(x, y - 1.0) || !seen(x, y - 2.0) {
                b'K' // the lashes, two thick
            } else if !seen(x - 1.0, y) || !seen(x + 1.0, y) {
                if v < 0.62 { b'K' } else { b'I' }
            } else if !seen(x, y + 1.0) {
                b'I'
            } else if ((x - cx) / l.pupil.0).hypot((y - cy + 0.5) / l.pupil.1) < 1.0 {
                b'K'
            } else if v < 0.36 {
                b'I'
            } else if v < 0.62 {
                b'E'
            } else if v < 0.8 {
                b'e'
            } else {
                b'i'
            }
        });
        // the outer lashes flick up
        let (edge, lid) = (x + out * (l.r.0 as i32 - 1), (top + l.lid).round() as i32);
        for (dx, dy) in [(0, 1), (1, 1), (2, 0), (1, 2), (2, 3), (3, 2)] {
            self.put(edge + out * dx, lid + dy, b'K');
        }
        // lights: a big one at the upper left and a small one across, the same way round in both eyes
        let (big, small): (&[&str], &[&str]) = match l.light {
            1 => (&[".WW.", "WWWW", "WWWW", ".WW."], &["WW", "WW"]),
            _ => (&[".WWW.", "WWWWW", "WWWWW", "WWWWW", ".WWW."], &[".W.", "WWW", ".W."]),
        };
        self.stamp(big, x - l.r.0 as i32 + l.light as i32, lid + 2, false);
        self.stamp(small, x + 1, y + 2, false);
    }
}

/// An open eye: half its size, half its pupil's, how big the lights in it are, and how far the lid is down.
#[derive(Clone, Copy)]
struct Look {
    r: Spot,
    pupil: Spot,
    light: u8,
    lid: f32,
}

/// A palette grid of the frame, W × H, one byte per grid pixel ('.' = empty).
pub fn grid(f: Frame) -> Vec<u8> {
    let a = &mut Art(vec![b'.'; (W * H) as usize]);
    let (k, act) = (f.tick as i32, f.act);
    let r = FINE * f.rig as i32; // the whole rabbit up and down
    // a hungry belly shakes, a happy one sways
    let sway = match act {
        Act::Hungry => (k % 2) * 2 - 1,
        Act::Love | Act::Plead | Act::Shy => ((k / 2) % 4 == 1) as i32 - ((k / 2) % 4 == 3) as i32,
        _ => 0,
    };
    // the head sinks twice as far as the body when it breathes or lands
    let (bx, by) = (FINE * f.body.0 as i32, f.body.1 as i32 + r);
    let (hx, hy) = (bx + if act == Act::Hungry { 0 } else { sway * 2 }, by + f.body.1 as i32);
    let (px, py, qx, qy) = (bx as f32, by as f32, hx as f32, hy as f32);
    let leap = f.legs == Legs::WalkB;
    let reading = act == Act::Phone;
    let ping = reading && k >= 4; // the message is here
    let smitten = reading && k >= 8;
    let droop = matches!(act, Act::Plead | Act::Hungry) || f.eyes == Eyes::Sad;

    // ears: up when lively, one folded every day, both down when it pleads; the wind presses them in a leap
    if !droop {
        let up = matches!(act, Act::Star | Act::Love | Act::Shiny) || ping || matches!(f.eyes, Eyes::Happy | Eyes::Wide) || leap;
        let twitch = if act == Act::None && f.tick == 3 { 2.0 } else { 0.0 };
        let (lean, top) = if leap && f.tick == 0 { (6.0, 19.0) } else { (1.0, 14.5) }; // pressed down by the wind on the way up
        for s in [-1.0, 1.0] {
            if s > 0.0 && !up {
                // the stem, then the tip folded over it
                let (x, y) = (47.0 + qx, qy);
                a.shape(limb([(x, 33.0 + y, 3.6), (x + 2.0, 23.0 + y, 5.0), (x + 4.0, 20.0 + y, 4.0)]), LINE, |_, _| b'F');
                a.fill(limb([(x, 32.0 + y, 1.8), (x + 1.0, 24.0 + y, 2.5)]), |_, py| if py > 27.0 + y { b'N' } else { b'n' });
                a.shape(limb([(x + 2.5, 19.5 + y, 3.6), (x + 8.0, 21.0 + y, 4.4), (x + 10.5, 28.0 + y, 3.0)]), LINE, |px, py| {
                    if px - x > 10.0 || py - y > 28.0 { b'w' } else { b'F' }
                });
                continue;
            }
            let (lean, top) = if s < 0.0 { (lean + twitch, top + twitch) } else { (lean, top) };
            let x = |v: f32| 39.0 + s * v + qx;
            let ear = |w: f32, d: f32| limb([(x(8.0), 33.0 + qy, 3.6 * w), (x(9.0 + lean * 0.4), (33.0 + top) / 2.0 + qy, 5.3 * w), (x(9.0 + lean), top + d + qy, 2.8 * w)]);
            a.shape(ear(1.0, 0.0), LINE, |px, _| if px > x(9.0) + 3.0 { b'w' } else { b'F' });
            a.fill(ear(0.5, 1.5), |_, y| if y > 25.0 + qy { b'N' } else { b'n' });
        }
    }
    if droop {
        for s in [-1.0, 1.0] {
            let x = |v: f32| 39.0 + s * v + qx;
            a.shape(limb([(x(12.0), 31.0 + qy, 3.0), (x(20.0), 33.0 + qy, 4.4), (x(23.5), 38.0 + qy, 5.0), (x(23.0), 51.0 + qy, 3.8)]), LINE, |_, y| if y > 50.0 + qy { b'w' } else { b'F' });
            a.fill(limb([(x(23.8), 40.0 + qy, 2.4), (x(23.2), 50.5 + qy, 1.8)]), |_, y| if y > 47.0 + qy { b'N' } else { b'n' });
        }
    }
    // tail: a puff
    let (tx, ty) = (52.5 + px, 60.0 + py);
    a.shape(|x, y| [(0.0, 0.0, 4.2), (2.6, -2.0, 2.6), (3.2, 1.6, 2.4)].iter().any(|c| (x - tx - c.0).hypot(y - ty - c.1) <= c.2), LINE, fur((tx, ty), (5.5, 5.5)));
    // feet: soles down, or kicked out in a leap
    let ground = 67.0 + r as f32;
    match f.legs {
        Legs::WalkB => [28.0, 50.0].map(|x| a.foot(x + px, ground - 1.0, false)),
        Legs::Up => [32.0, 46.0].map(|x| a.foot(x, ground - 1.0, false)),
        Legs::Splay => [26.0, 52.0].map(|x| a.foot(x, ground - 2.0, true)),
        _ => [(), ()],
    };
    // body: a pear, in the shade under the chin
    let (cx, cy) = (39.0 + px + if act == Act::Hungry { sway as f32 } else { 0.0 }, 58.5 + py);
    let soft = fur((cx, cy), (13.5, 11.0));
    a.shape(
        |x, y| round((cx, cy), (11.4 + 1.6 * ((y - cy) / 9.8).clamp(-1.0, 1.0), 9.8), 2.5)(x, y),
        LINE,
        |x, y| if y < 54.0 + qy { b'v' } else if y < 55.5 + qy { b'w' } else { soft(x, y) },
    );
    if matches!(f.legs, Legs::Stand | Legs::WalkA | Legs::TapA | Legs::TapB) {
        a.foot(32.5, ground, true);
        a.foot(45.5, ground, true);
    }
    // head, wider at the cheeks, with a little tuft
    let (cx, cy) = (39.0 + qx, 39.5 + qy);
    a.shape(|x, y| round((cx, cy), (19.0 + 1.2 * ((y - cy) / 13.5).clamp(-1.0, 1.0), 13.5), 2.45)(x, y), LINE, fur((cx, cy), (20.0, 14.0)));
    a.stamp(&["....oo.....", "...oFFo.oo.", "..oFFFfoFfo", "..FFFFFFFw.", "...wF.wF..."], 34 + hx, 23 + hy, false);

    // face
    let blush = smitten || !matches!(act, Act::None | Act::Hungry | Act::Carrot | Act::Phone);
    for x in [24.5, 53.5] {
        a.fill(round((x + qx, 47.5 + qy), if blush { (4.2, 2.6) } else { (3.4, 2.1) }, 2.0), |_, _| b'C');
        if blush {
            for i in [-3, -1, 1] {
                a.stamp(&[".c", "c."], (x + qx) as i32 + i, 47 + hy, false);
            }
        }
    }
    let normal = Look { r: (5.5, 6.5), pupil: (2.2, 3.0), light: 1, lid: 0.0 };
    let shiny = Look { r: (6.0, 7.0), pupil: (2.0, 2.4), light: 2, lid: 0.0 };
    let open = match (act, f.eyes) {
        (Act::Love | Act::Star | Act::Shy, _) => None,
        (Act::Phone, _) if smitten => None,
        (Act::Phone, _) if ping => Some(shiny),
        (Act::Phone, _) => Some(normal),
        (Act::Carrot, _) if k % 4 < 2 => None,
        (Act::Shiny | Act::Plead | Act::Hungry | Act::Carrot, _) | (_, Eyes::Sad) => Some(shiny),
        (_, Eyes::Open) => Some(normal),
        (_, Eyes::Squint) => Some(Look { lid: 3.5, ..normal }), // half closed, musing
        (_, Eyes::Wide) => Some(Look { pupil: (1.6, 1.8), light: 1, ..shiny }),
        (_, Eyes::Blink | Eyes::Happy) => None,
    };
    let (lx, ly) = if reading && !smitten { (1, 1) } else { (f.look.0 as i32, f.look.1 as i32) };
    let beat = (matches!(act, Act::Love | Act::Phone) && k % 4 < 2) as i32; // heart eyes beat
    for left in [true, false] {
        let (x, y) = (if left { 29 } else { 48 } + hx + lx, 40 + hy + ly);
        let shut: &[&str] = match (open, act, f.eyes) {
            (Some(l), ..) if left || act != Act::Wink => {
                a.eye(x, y, &l, left);
                continue;
            }
            (_, Act::Love | Act::Phone, _) => &HEART_EYE,
            (_, Act::Star, _) => &STAR_EYE,
            (_, Act::Shy, _) => &SHY,
            (_, _, Eyes::Blink) => &BLINK,
            _ => &HAPPY,
        };
        a.stamp(shut, x - shut[0].len() as i32 / 2, y - shut.len() as i32 / 2 - beat, !left);
    }
    if droop {
        // worried brows
        a.stamp(&["...oo", ".ooo.", "oo..."], 27 + hx, 29 + hy, false);
        a.stamp(&["...oo", ".ooo.", "oo..."], 46 + hx, 29 + hy, true);
    }
    a.stamp(&["ppp", ".p."], 37 + hx, 45 + hy, false);
    let laugh: &[&str] = &["mmmmmmm", "mtttttm", ".mtttm.", "..mmm.."];
    let mouth: &[&str] = match act {
        Act::Star | Act::Love => laugh,
        Act::Phone if smitten => laugh,
        Act::Phone if ping => &["..mmm..", "..mtm..", "..mmm.."],
        Act::Hungry => &["..mmm..", ".mtttm.", ".mtttm.", "..mmm.."],
        Act::Plead => &["..mmm..", ".m...m."],
        Act::Carrot if k % 2 == 0 => &["..mmm..", ".mtttm.", "..mmm.."],
        _ if f.eyes == Eyes::Sad => &["..mmm..", ".m...m.", "m.....m"],
        _ if f.eyes == Eyes::Happy => laugh,
        _ => &["m..m..m", ".mm.mm."],
    };
    a.stamp(mouth, 35 + hx, 47 + hy, false);
    if f.eyes == Eyes::Sad {
        for x in [28, 47] {
            a.stamp(&[".T.", ".T.", "TLT", "TTT", ".T."], x + hx, 48 + hy, false);
        }
    }

    // necklace: the diamond's light on the fur, wider with every glint, a fine chain, and the stone
    let glow = if act == Act::None && f.tick == 0 { 0.0 } else { 1.0 };
    for (r, c) in [(6.0, b'f'), (4.9, b'w'), (3.8, b'L')] {
        a.fill(round((39.0 + px, 60.0 + py), (r + glow, r + glow - 0.4), 2.0), |_, _| c);
    }
    for (i, y) in (0..).zip([0, 1, 2, 2, 3, 3, 4, 4]) {
        let c = if i % 2 == 0 { b'G' } else { b'g' };
        a.put(30 + i + bx, 53 + y + by, c);
        a.put(47 - i + bx, 53 + y + by, c);
    }
    a.stamp(&GEM, 36 + bx, 57 + by, false);

    // what it holds
    if act == Act::Carrot {
        let bite = (k / 4 % 2) as f32 * 3.0; // two bites
        let (x, y) = (35.0 + px, 53.0 + py);
        for (dx, dy, c) in [(19.0, 11.0, b'V'), (14.5, 17.0, b'V'), (18.0, 14.5, b'U')] {
            a.shape(limb([(x + 12.0, y + 10.5, 1.4), (x + dx, y + dy, 2.2)]), (b'U', b'U'), |_, _| c);
        }
        a.shape(limb([(x + bite, y + bite * 0.8, 1.8 + bite * 0.35), (x + 11.5, y + 9.5, 4.4)]), (b'r', b'r'), |px, py| if (px - x) - (py - y) > 2.6 { b'A' } else { b'R' });
        for (dx, dy) in [(4, 4), (7, 7), (11, 7)] {
            a.stamp(&["rr"], x as i32 + dx, y as i32 + dy, false);
        }
    }
    if reading {
        // the phone, turned so we can read along: Spidey on top, hearts coming in below
        let (x, y) = (57 + bx, 41 + by - (k == 4 || k == 6) as i32); // it buzzes as the message arrives
        a.card(x, y, 16, 25, b'x', b'P');
        for j in 2..23 {
            for i in 2..14 {
                a.put(x + i, y + j, if j == 8 { b's' } else { b'S' });
            }
        }
        a.stamp(&[".111.", "14141", "14141", ".111."], x + 3, y + 3, false);
        a.stamp(&["xxxx", "....", "sss."], x + 9, y + 3, false);
        let from = y + 23 - ((k - 3).max(0) * 2).min(13);
        for i in 0..3 {
            for (j, line) in (from + i * 6..).zip(SMALL_HEART) {
                if (y + 9..y + 23).contains(&j) {
                    a.stamp(&[line], x + if i % 2 == 0 { 3 } else { 8 }, j, false);
                }
            }
        }
    }
    let (left, right): (Spot, Spot) = match (act, f.legs) {
        (Act::Phone, _) if smitten => ((22.0, 50.0), (57.0, 58.0)), // a paw on the cheek
        (Act::Phone, _) => ((30.0, 61.0), (57.0, 58.0)),
        (Act::Plead, _) => ((35.0, 55.0), (43.0, 55.0)), // together under the chin
        (Act::Love | Act::Shiny | Act::Shy, _) => ((22.0, 50.0), (56.0, 50.0)), // on the cheeks
        (Act::Hungry, _) => ((33.0, 64.0), (45.0, 64.0)), // on the belly
        (Act::Carrot, _) => ((34.0, 62.0), (51.0, 60.0)),
        (Act::Wink, _) => ((28.0, 61.0), (61.0, 43.0)), // a little wave
        (Act::Star, _) | (_, Legs::Up) => ((20.0, 51.0), (58.0, 51.0)),
        (_, Legs::TapA) => ((31.0, 55.0), (50.0, 61.0)),
        (_, Legs::TapB) => ((28.0, 61.0), (47.0, 55.0)),
        (_, Legs::WalkB) => ((23.0, 54.0), (55.0, 54.0)),
        (_, Legs::WalkA) => ((26.0, 64.0), (52.0, 64.0)),
        (_, Legs::Splay) => ((25.0, 62.0), (53.0, 62.0)),
        _ => ((27.5, 61.0), (50.5, 61.0)),
    };
    let s = px + (if act == Act::Hungry { sway } else { sway * 2 }) as f32;
    a.arm((29.5 + px, 56.0 + py), (left.0 + s, left.1 + py));
    a.arm((48.5 + px, 56.0 + py), (right.0 + s, right.1 + py));

    // effects
    let float = |k: i32, from: i32| from - 2 * (k % 8) + r;
    match act {
        Act::None => {
            match f.tick {
                1 => a.stamp(&GLINT, 40 + bx, 57 + by, false),
                2 => a.stamp(&BIG_GLINT, 32 + bx, 55 + by, false),
                _ => {}
            }
            if let Some(i) = f.spin {
                // it dreams of a carrot
                let y = 13 + r - i as i32 % 3 * 2;
                a.shape(round((61.0, 27.0 + r as f32), (2.0, 2.0), 2.0), LINE, |_, _| b'F');
                a.shape(|px, py| [(0.0, 0.0, 6.8), (-5.0, 1.5, 4.4), (4.6, 1.5, 4.4)].iter().any(|c| (px - 68.0 - c.0).hypot(py - y as f32 - c.1) <= c.2), LINE, |_, _| b'F');
                a.stamp(&[".....VUV", "....VVU.", "..RRRrVU", ".RARR...", "RARrR...", "RRR.....", "r......."], 64, y - 3, false);
            }
            if f.eyes == Eyes::Happy && f.rig < 0 {
                a.stamp(&SMALL_STAR, 7, 38 + r, false);
                a.stamp(&SMALL_STAR, 66, 32 + r, false);
            }
        }
        Act::Hungry => {
            // the belly sounds: arcs running outward
            for i in 0..=(k % 4).min(2) {
                let reach = 22.0 + 5.0 * i as f32;
                for step in -20..=20 {
                    let v = step as f32 / 20.0 * (0.08 + 0.03 * i as f32) * std::f32::consts::PI;
                    for s in [-1.0, 1.0] {
                        a.stamp(&["ZZ"], (38.5 + s * reach * v.cos()) as i32, (62.0 + reach * v.sin()) as i32 + r, false);
                    }
                }
            }
        }
        Act::Carrot => {
            if k % 2 == 0 {
                a.stamp(&["R......", ".....R.", "..r...."], 27 + bx, 53 + by, false);
            }
        }
        Act::Love => {
            a.stamp(&HEART, 2, float(k, 34), false);
            a.stamp(&SMALL_HEART, 11, float(k + 4, 26), false);
            a.stamp(&HEART, 67, float(k + 3, 32), false);
            a.stamp(&SMALL_HEART, 62, float(k + 6, 22), false);
        }
        Act::Star => {
            for (i, (x, y)) in (0..).zip([(3, 16), (66, 12), (5, 52), (66, 52)]) {
                if (k + i) % 3 != 0 {
                    a.stamp(&STAR, x, y + r, false);
                } else {
                    a.stamp(&SMALL_STAR, x + 2, y + 2 + r, false);
                }
            }
        }
        Act::Shiny => {
            for (on, x, y) in [(k % 4 < 2, 4, 18), (k % 4 >= 2, 65, 22)] {
                if on {
                    a.stamp(&STAR, x, y + r, false);
                } else {
                    a.stamp(&SMALL_STAR, x + 2, y + 2 + r, false);
                }
            }
            a.stamp(&SMALL_HEART, 68, 54 + r - 2 * (k % 4), false);
        }
        Act::Wink => {
            if k % 4 < 3 {
                a.stamp(&BIG_GLINT, 32 + bx, 55 + by, false);
            }
            a.stamp(&HEART, 66, 24 + r - k % 8, false);
        }
        Act::Plead => a.stamp(&SMALL_HEART, 69, float(k, 32), false),
        Act::Shy => {
            for x in [8, 64] {
                a.stamp(&["...cc.", "..cc..", "...cc.", "....cc", "...cc.", "..cc.."], x, 20 + r - k % 2 * 2, k % 4 < 2);
            }
        }
        Act::Phone => {
            if k == 4 {
                a.card(63, 28 + r, 10, 8, b'o', b'F'); // popping up
            } else if ping {
                let y = 17 + r - (k == 5) as i32;
                a.card(54, y, 24, 16, b'o', b'F');
                a.stamp(&["FFF", "oFo", ".o."], 65, y + 15, false);
                a.stamp(&SPIDEY, 56, y + 3, false);
                a.stamp(&HEART, 67, y + 4 - (k % 4 < 2) as i32, false);
            }
            if smitten {
                a.stamp(&HEART, 3, float(k, 38), false);
                a.stamp(&SMALL_HEART, 12, float(k + 4, 28), false);
            }
        }
    }
    std::mem::take(&mut a.0)
}
