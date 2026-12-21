//! The pixel pet. A frame is a small key; pixels are premultiplied BGRA. The art of each pet is in its own file.
use crate::{custom, skin::Skin};

#[cfg(any(not(feature = "solo"), feature = "bunny"))]
#[path = "bunny.rs"]
pub mod bunny;
#[cfg(any(not(feature = "solo"), feature = "pig"))]
#[path = "pig.rs"]
pub mod pig;
#[cfg(not(feature = "solo"))]
#[path = "spider.rs"]
pub mod spider;

/// Sprite grid: 39 wide; 10 spare rows on top (spinning web, hops) plus 26 for the spider.
pub const GW: i32 = 39;
pub const GH: i32 = 36;
const Y0: i32 = 10;
/// Canvas row of the feet (the shadow row sits on it).
pub const FEET: i32 = Y0 + 25;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Eyes { Open, Blink, Squint, Happy, Sad, Wide }

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Legs { Stand, WalkA, WalkB, TapA, TapB, Splay, Up }

/// A little scene with its own eyes, paws and effects. Only a pet with `Skin::lively` draws them.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "pig", allow(dead_code))]
pub enum Act {
    None,
    Hungry, // the belly rumbles, with sound rays
    Carrot, // nibbles one
    Love,   // heart eyes
    Star,   // star eyes
    Shiny,  // big glistening eyes
    Plead,  // wants to be spoiled
    Wink,   // shows off the diamond
    Shy,
}

/// Everything that decides one picture. Small and hashable, so frames can be cached.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Frame {
    pub legs: Legs,
    pub eyes: Eyes,
    pub body: (i8, i8), // breathing and shivering, in sprite pixels
    pub rig: i8,        // hops: the whole spider, up is negative
    pub spin: Option<u8>,
    pub look: (i8, i8), // eyes toward the cursor, -1..1
    pub shadow: u8,     // percent
    pub thread: bool,   // a short strand above, while hanging
    pub act: Act,
    pub tick: u8, // step of the act; when idle 1 and 2 = the diamond glints, 3 = an ear twitches
}

impl Frame {
    pub const REST: Frame = Frame { legs: Legs::Stand, eyes: Eyes::Open, body: (0, 0), rig: 0, spin: None, look: (0, 0), shadow: 100, thread: false, act: Act::None, tick: 0 };
}

/// Pixels of the frame in the user's colour, `s` screen pixels per sprite pixel: (GW*s) × (GH*s) premultiplied BGRA.
pub fn render(skin: &Skin, f: Frame, hue: u8, s: i32) -> Vec<u8> {
    let (w, h) = (GW * s, GH * s);
    let mut px = vec![0u8; (w * h * 4) as usize];
    // the shadow lies under the spider, so it goes in first and is not part of the grid
    let a = (f.shadow as u32 * 115 / 100) as u8;
    if a > 0 {
        for y in FEET * s..(FEET + 1) * s {
            for x in 11 * s..28 * s {
                px[((y * w + x) * 4 + 3) as usize] = a;
            }
        }
    }
    let g = (skin.grid)(f);
    for gy in 0..GH {
        for gx in 0..GW {
            let key = g[(gy * GW + gx) as usize];
            let Some(c) = (skin.colour)(key) else { continue };
            let c = if skin.keep.contains(&key) { c } else { custom::tint(c, hue) };
            for y in gy * s..(gy + 1) * s {
                let at = ((y * w + gx * s) * 4) as usize;
                for p in px[at..at + (s * 4) as usize].chunks_mut(4) {
                    p.copy_from_slice(&c);
                }
            }
        }
    }
    px
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::skin::PETS;

    fn count(grid: fn(Frame) -> Vec<u8>, f: Frame, c: u8) -> usize {
        grid(f).iter().filter(|&&p| p == c).count()
    }

    #[cfg(not(feature = "solo"))]
    #[test]
    fn rest_frame_has_a_red_head_blue_body_and_two_white_eyes() {
        let grid = spider::grid;
        let f = Frame::REST;
        let (r, b, w) = (count(grid, f, b'R'), count(grid, f, b'B'), count(grid, f, b'W'));
        assert!(r > 60 && b > 60 && w > 20, "red {r} blue {b} white {w}");
        // symmetric at rest: both eyes have the same number of white pixels
        let g = grid(f);
        let white = |x0: i32, x1: i32| (0..GH).flat_map(|y| (x0..x1).map(move |x| (x, y))).filter(|&(x, y)| g[(y * GW + x) as usize] == b'W').count();
        assert_eq!(white(0, 19), white(20, GW));
    }

    #[test]
    fn every_pose_and_eye_draws_something_different() {
        for grid in PETS.map(|p| p.grid) {
            let legs = [Legs::Stand, Legs::WalkA, Legs::WalkB, Legs::TapA, Legs::TapB, Legs::Splay, Legs::Up];
            let eyes = [Eyes::Blink, Eyes::Squint, Eyes::Happy, Eyes::Sad, Eyes::Wide];
            let mut seen = std::collections::HashSet::new();
            for l in legs {
                assert!(seen.insert(grid(Frame { legs: l, ..Frame::REST })), "{l:?} same as another pose");
            }
            for e in eyes {
                assert!(seen.insert(grid(Frame { eyes: e, ..Frame::REST })), "{e:?} same as another");
            }
            assert_eq!(count(grid, Frame { eyes: Eyes::Blink, ..Frame::REST }, b'W'), 0);
            assert!((0..3).all(|i| seen.insert(grid(Frame { spin: Some(i), ..Frame::REST }))), "spin frames differ");
        }
    }

    #[test]
    fn standing_feet_touch_the_feet_row_and_hops_lift_them() {
        for grid in PETS.map(|p| p.grid) {
            let lowest = |f: Frame| (0..GH).rev().find(|&y| (0..GW).any(|x| grid(f)[(y * GW + x) as usize] == b'b')).unwrap();
            assert_eq!(lowest(Frame::REST), Y0 + 24);
            assert_eq!(lowest(Frame { rig: -4, ..Frame::REST }), Y0 + 20);
        }
    }

    #[test]
    fn pixels_are_premultiplied_and_scaled() {
        let px = render(PETS[0], Frame::REST, 0, 3);
        assert_eq!(px.len(), (GW * 3 * GH * 3 * 4) as usize);
        assert!(px.chunks(4).all(|c| c[..3].iter().all(|v| *v <= c[3])));
        assert_eq!(px[3], 0, "corner stays transparent, so clicks pass through");
    }

    #[cfg(any(not(feature = "solo"), feature = "bunny"))]
    #[test]
    fn every_act_of_the_rabbit_looks_different_and_moves_and_the_diamond_always_shows() {
        let mut seen = std::collections::HashSet::new();
        for act in [Act::Hungry, Act::Carrot, Act::Love, Act::Star, Act::Shiny, Act::Plead, Act::Wink, Act::Shy] {
            let steps: std::collections::HashSet<_> = (0..8).map(|tick| bunny::grid(Frame { act, tick, ..Frame::REST })).collect();
            assert!(steps.len() >= 2, "{act:?} stands still");
            for g in steps {
                assert!(g.iter().any(|c| matches!(c, b'D' | b'd' | b'L')), "{act:?} hides the diamond");
                assert!(seen.insert(g), "{act:?} same as another");
            }
        }
    }
}
