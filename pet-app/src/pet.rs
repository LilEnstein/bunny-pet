//! What one Spidey is doing and how that looks at a given moment. No Win32 here, so it is tested on its own.

use crate::sprite::{Act, Eyes, Frame, Legs};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum State {
    Idle,
    Walk,
    Think,
    Done,
    Error,
    Startle,
    Hang,
    Air, // jumping or falling between perches
    Held, // carried by the cursor, dangling on a short strand
    Swing, // shot a strand up and is swinging on it to another perch
}

pub const ALL: [State; 7] = [
    State::Idle,
    State::Walk,
    State::Think,
    State::Done,
    State::Error,
    State::Startle,
    State::Hang,
];

/// Small xorshift; the pet only needs "somewhat random".
pub struct Rng(u64);
impl Rng {
    pub fn new(seed: u64) -> Rng {
        Rng(seed | 1)
    }
    pub fn unit(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 40) as f32 / (1u64 << 24) as f32
    }
}

/// A floor segment in screen pixels: the spider's feet stay on `y`, its centre between x0 and x1.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Floor {
    pub x0: f32,
    pub x1: f32,
    pub y: f32,
}

pub struct Pet {
    pub x: f32, // centre, screen pixels
    pub y: f32, // feet
    pub state: State,
    pub t: f32,     // seconds in this state
    pub clock: f32, // seconds since start, for blinking and breathing
    target: f32,
    wait: f32,
    pub look: (i8, i8),
    /// The state to fall back to after a short one (startle, done, error); None = idle.
    pub mood: State,
    pub pinned: bool, // a forced state from the menu or the tour: no wandering
    /// Set when the spider has rested long enough and wants to go somewhere; the caller picks where.
    pub bored: bool,
    pub vx: f32,
    pub vy: f32,
    /// A jump's landing point and when it is due; None while just falling.
    pub aim: Option<(f32, f32, f32)>,
    pub swing: Option<Swing>,
    pub lively: bool, // hops instead of walking, plays acts, uses no silk
    pub act: Act,     // played while idle
    pub act_t: f32,
}

/// One hop: seconds, the part of them on the ground, and its height in sprite pixels.
const HOP: (f32, f32, f32) = (0.5, 0.26, 7.0);
const ACT_SECS: f32 = 3.2;

/// Seconds the strand takes to fly up and stick before the swing starts.
pub const SHOOT: f32 = 0.2;
/// The strand leaves the body this many sprite pixels above the feet (top of the abdomen).
pub const ATTACH: f32 = 22.0;

/// A swing on a strand around an anchor: from angle a0 at radius r0 to a1 at r1 (angles from straight down).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Swing {
    pub ax: f32,
    pub ay: f32,
    a0: f32,
    a1: f32,
    r0: f32,
    r1: f32,
    dur: f32,
    att: f32,
    to: (f32, f32),
}

pub const GRAVITY: f32 = 2600.0; // screen px/s² at 3× scale

pub const WALK_SPEED: f32 = 23.0; // sprite pixels per second (70 screen px at 3×)

impl Pet {
    pub fn new(x: f32, y: f32) -> Pet {
        Pet { x, y, state: State::Idle, t: 0.0, clock: 0.0, target: x, wait: 3.0, look: (0, 0), mood: State::Idle, pinned: false, bored: false, vx: 0.0, vy: 0.0, aim: None, swing: None, lively: false, act: Act::None, act_t: 0.0 }
    }

    pub fn set(&mut self, s: State) {
        // a hopper has no silk to hang on
        let s = if s == State::Hang && self.lively { State::Idle } else { s };
        if s != self.state {
            self.state = s;
            self.t = 0.0;
        }
    }

    /// Stay here while the user is busy with it: a walk ends, a rest goes on.
    pub fn hold(&mut self) {
        if self.pinned {
            return;
        }
        if self.state == State::Walk && self.hop() == 0.0 {
            self.set(State::Idle);
        }
        if self.state == State::Idle {
            (self.t, self.bored) = (0.0, false);
        }
    }

    /// Play an act, if it is free to.
    pub fn perform(&mut self, act: Act) -> bool {
        let free = act != Act::None && self.lively && !self.pinned && matches!(self.state, State::Idle | State::Walk | State::Startle);
        if free {
            self.set(State::Idle);
            (self.act, self.act_t, self.bored) = (act, 0.0, false);
        }
        free
    }

    /// How high a hop has it off the ground now, in sprite pixels.
    pub fn hop(&self) -> f32 {
        let p = (self.t / HOP.0).fract();
        if !self.lively || self.state != State::Walk || p < HOP.1 {
            return 0.0;
        }
        HOP.2 * (std::f32::consts::PI * (p - HOP.1) / (1.0 - HOP.1)).sin()
    }

    pub fn walk_to(&mut self, x: f32) {
        self.target = x;
        self.set(State::Walk);
    }

    /// A ballistic hop that ends with the feet at (tx, ty) after a time that grows with the distance.
    pub fn jump_to(&mut self, tx: f32, ty: f32, scale: f32) {
        let g = GRAVITY * scale / 3.0;
        let d = (tx - self.x).hypot(ty - self.y);
        let time = 0.45 + d / (1800.0 * scale / 3.0);
        self.vx = (tx - self.x) / time;
        self.vy = (ty - self.y - 0.5 * g * time * time) / time;
        self.aim = Some((tx, ty, time));
        self.set(State::Air);
    }

    /// Shoot a strand up to the ceiling (`top`, the screen's top edge) midway to the target, then swing over on it.
    pub fn sling_to(&mut self, tx: f32, ty: f32, top: f32, scale: f32) {
        let att = ATTACH * scale;
        let (sx, sy, ex, ey) = (self.x, self.y - att, tx, ty - att);
        let (ax, ay) = ((sx + ex) / 2.0, top);
        let (a0, a1) = ((sx - ax).atan2(sy - ay), (ex - ax).atan2(ey - ay));
        self.swing = Some(Swing {
            ax, ay, a0, a1,
            r0: (sx - ax).hypot(sy - ay),
            r1: (ex - ax).hypot(ey - ay),
            dur: 0.9 + (a1 - a0).abs() * 0.42,
            att,
            to: (tx, ty),
        });
        self.set(State::Swing);
    }

    /// Where the strand meets the body, in screen pixels.
    pub fn attach_point(&self, scale: f32) -> (f32, f32) {
        (self.x, self.y - ATTACH * scale)
    }

    /// Move along the swing for the time in this state; true once it reaches the target.
    pub fn swing_step(&mut self) -> bool {
        let Some(sw) = self.swing else { return true };
        if self.t < SHOOT {
            return false;
        }
        let u = ((self.t - SHOOT) / sw.dur).min(1.0);
        let e = u * u * (3.0 - 2.0 * u);
        let a = sw.a0 + (sw.a1 - sw.a0) * e;
        // reel in a little at the bottom of the arc, like pulling on the line
        let r = sw.r0 + (sw.r1 - sw.r0) * e - 0.12 * sw.r0.min(sw.r1) * (std::f32::consts::PI * e).sin();
        self.x = sw.ax + r * a.sin();
        self.y = sw.ay + r * a.cos() + sw.att;
        if u >= 1.0 {
            (self.x, self.y) = sw.to;
            self.swing = None;
            return true;
        }
        false
    }

    pub fn fall(&mut self) {
        self.vx = 0.0;
        self.vy = 0.0;
        self.aim = None;
        self.swing = None;
        self.set(State::Air);
    }

    /// Feet down on a perch at height y: a little startle as it lands.
    pub fn land(&mut self, y: f32) {
        self.y = y;
        self.aim = None;
        self.mood = if self.pinned { self.mood } else { State::Idle };
        self.set(State::Startle);
        self.t = 0.35; // only the end of the startle: a short bounce
        self.wait = 4.0 + self.wait * 0.5; // look around a while before the next trip
    }

    /// Flight for `dt`; true when a jump reached its landing point.
    pub fn fly(&mut self, dt: f32, scale: f32) -> bool {
        let g = GRAVITY * scale / 3.0;
        if let Some((tx, ty, time)) = self.aim {
            if self.t + dt >= time {
                (self.x, self.y) = (tx, ty);
                return true;
            }
        }
        self.vy = (self.vy + g * dt).min(3000.0 * scale / 3.0);
        self.x += self.vx * dt;
        self.y += self.vy * dt;
        false
    }

    /// Held by the cursor at (cx, cy), the top of the strand: the body swings under it on a spring,
    /// and its velocity carries over as a throw when it is let go.
    pub fn dangle(&mut self, cx: f32, cy: f32, dt: f32, scale: f32) {
        let dt = dt.max(1e-3);
        self.vx += ((cx - self.x) * 90.0 - self.vx * 7.0) * dt;
        self.x += self.vx * dt;
        let ny = cy + crate::sprite::FEET as f32 * scale;
        self.vy = 0.7 * self.vy + 0.3 * (ny - self.y) / dt;
        self.y = ny;
    }

    pub fn poke(&mut self) {
        if matches!(self.state, State::Idle | State::Walk) {
            self.set(State::Startle);
        }
    }

    /// Advance by `dt` seconds on `floor`; `scale` is screen pixels per sprite pixel. In the air the caller flies.
    pub fn step(&mut self, dt: f32, floor: Floor, scale: f32, rng: &mut Rng) {
        self.t += dt;
        self.clock += dt;
        if self.act != Act::None {
            self.act_t += dt;
            if self.state == State::Idle && self.act_t < ACT_SECS {
                self.t = 0.0; // stay for the whole act
            } else {
                self.act = Act::None;
            }
        }
        if matches!(self.state, State::Air | State::Held | State::Swing) {
            return;
        }
        self.y = floor.y;
        self.x = self.x.clamp(floor.x0, floor.x1);
        match self.state {
            State::Startle if self.t > 0.7 => self.set(self.mood),
            State::Walk => {
                // a hopper only moves while it is off the ground, a bit faster than the others walk
                let hop = self.hop();
                let speed = if !self.lively { 1.0 } else if hop > 0.0 { 2.0 } else { 0.0 };
                let step = WALK_SPEED * speed * scale * dt;
                let d = self.target - self.x;
                if d.abs() <= step {
                    self.x = self.target;
                    if self.pinned {
                        // told to keep walking: turn round
                        self.target = if self.x - floor.x0 > floor.x1 - self.x { floor.x0 } else { floor.x1 };
                    } else if hop == 0.0 {
                        self.set(State::Idle);
                        self.wait = 2.5 + rng.unit() * 5.0;
                    }
                } else {
                    self.x += step * d.signum();
                }
            }
            State::Idle if !self.pinned && self.t > self.wait && !self.bored && rng.unit() < 0.3 => {
                self.bored = true;
                self.t = 0.0;
                self.wait = 3.0 + rng.unit() * 5.0;
            }
            State::Idle if !self.pinned && self.t > self.wait => {
                // walk somewhere at least a body length away
                let span = floor.x1 - floor.x0;
                let mut to = floor.x0 + rng.unit() * span;
                if (to - self.x).abs() < 40.0 * scale {
                    to = if self.x - floor.x0 > span / 2.0 { self.x - 60.0 * scale } else { self.x + 60.0 * scale };
                }
                self.target = to.clamp(floor.x0, floor.x1);
                self.set(State::Walk);
            }
            _ => {}
        }
    }

    /// Whether the picture can change soon (frames are 60 Hz then; otherwise a slow tick is enough).
    pub fn busy(&self) -> bool {
        !matches!(self.state, State::Idle | State::Error | State::Hang) || self.bored
    }

    pub fn frame(&self) -> Frame {
        let (t, c) = (self.t, self.clock);
        let phase = |period: f32, at: f32| (at / period).fract();
        let blink = phase(5.4, c) >= 0.94 && phase(5.4, c) < 0.97;
        let breathe = if phase(2.4, c) >= 0.5 { 1 } else { 0 };
        let base = Frame { look: self.look, body: (0, breathe), eyes: if blink { Eyes::Blink } else { Eyes::Open }, ..Frame::REST };
        match self.state {
            State::Idle if self.act != Act::None => Frame { act: self.act, tick: (self.act_t * 7.0) as u8 % if self.act == Act::Phone { 32 } else { 8 }, look: (0, 0), eyes: Eyes::Open, ..base },
            State::Idle if self.lively => {
                let glint = phase(3.2, c);
                let tick = if glint < 0.04 || (0.10..0.14).contains(&glint) { 1 } else if glint < 0.10 { 2 } else if phase(7.3, c) > 0.97 { 3 } else { 0 };
                Frame { tick, ..base }
            }
            State::Idle => base,
            State::Walk if self.lively => {
                let p = phase(HOP.0, t);
                if p < HOP.1 {
                    Frame { legs: Legs::WalkA, body: (0, 1), ..base }
                } else {
                    let falling = p > (1.0 + HOP.1) / 2.0;
                    Frame { legs: Legs::WalkB, body: (0, 0), eyes: if falling { base.eyes } else { Eyes::Happy }, shadow: 0, tick: falling as u8, ..base }
                }
            }
            State::Walk => {
                let a = phase(0.36, t) < 0.5;
                Frame { legs: if a { Legs::WalkA } else { Legs::WalkB }, body: (0, if a { 0 } else { 1 }), ..base }
            }
            State::Think => Frame {
                legs: if phase(0.5, t) < 0.5 { Legs::TapA } else { Legs::TapB },
                eyes: Eyes::Squint,
                spin: Some((phase(0.6, t) * 3.0) as u8),
                ..base
            },
            State::Done => {
                let p = phase(0.8, t);
                let rig = if p < 0.15 { 0 } else if p < 0.30 { -2 } else if p < 0.45 { -4 } else if p < 0.60 { -2 } else { 0 };
                Frame { legs: Legs::Up, eyes: Eyes::Happy, rig, shadow: if rig < 0 { 25 } else { 100 }, ..base }
            }
            State::Error => {
                let shiver = if t < 0.8 { if phase(0.16, t) < 0.5 { -1 } else { 1 } } else { 0 };
                Frame { legs: Legs::Splay, eyes: Eyes::Sad, rig: 1, body: (shiver, base.body.1), ..base }
            }
            State::Startle => {
                let rig = if t < 0.12 { -2 } else if t < 0.3 { -4 } else if t < 0.45 { -2 } else { 0 };
                Frame { legs: Legs::Up, eyes: Eyes::Wide, rig, look: (0, 0), ..base }
            }
            State::Hang => Frame { legs: Legs::Up, shadow: 0, thread: true, ..base },
            State::Swing => Frame { legs: Legs::Up, eyes: if self.t < SHOOT { Eyes::Squint } else { Eyes::Happy }, shadow: 0, ..base },
            State::Held => Frame { legs: Legs::Up, eyes: if self.t < 0.5 { Eyes::Wide } else { Eyes::Open }, shadow: 0, thread: !self.lively, ..base },
            State::Air => Frame { legs: Legs::Up, eyes: if self.vy > 0.0 { Eyes::Wide } else { Eyes::Open }, shadow: 0, ..base },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FLOOR: Floor = Floor { x0: 100.0, x1: 1800.0, y: 1040.0 };

    #[test]
    fn wanders_along_the_floor_and_stops() {
        let mut p = Pet::new(900.0, 0.0);
        let mut rng = Rng::new(7);
        let mut walked = 0;
        for _ in 0..60 * 120 {
            p.step(1.0 / 60.0, FLOOR, 3.0, &mut rng);
            assert!(p.x >= FLOOR.x0 && p.x <= FLOOR.x1 && p.y == FLOOR.y);
            if p.state == State::Walk {
                walked += 1;
            }
        }
        // two minutes: it walks part of the time, never all of it
        assert!(walked > 60 * 10 && walked < 60 * 100, "{walked}");
    }

    #[test]
    fn a_pinned_pet_stays_in_its_state_and_a_poke_returns_to_the_mood() {
        let mut p = Pet::new(900.0, 0.0);
        let mut rng = Rng::new(3);
        p.pinned = true;
        for _ in 0..600 {
            p.step(1.0 / 60.0, FLOOR, 3.0, &mut rng);
        }
        assert_eq!(p.state, State::Idle);
        p.poke();
        assert_eq!(p.state, State::Startle);
        for _ in 0..60 {
            p.step(1.0 / 60.0, FLOOR, 3.0, &mut rng);
        }
        assert_eq!(p.state, State::Idle);
    }

    #[test]
    fn a_swing_shoots_first_then_arcs_over_and_lands_on_the_target() {
        let mut p = Pet::new(100.0, 1000.0);
        p.sling_to(700.0, 800.0, 0.0, 3.0);
        let sw = p.swing.unwrap();
        assert!(sw.ay < 800.0 - ATTACH * 3.0, "anchor above both ends");
        let (mut last_x, mut landed) = (p.x, false);
        for i in 1..400 {
            p.t = i as f32 / 60.0;
            if p.swing_step() {
                landed = true;
                break;
            }
            if p.t < SHOOT {
                assert_eq!((p.x, p.y), (100.0, 1000.0), "holds still while the strand flies up");
            }
            assert!(p.x >= last_x - 0.01, "moves toward the target");
            let r = (p.x - sw.ax).hypot(p.y - ATTACH * 3.0 - sw.ay);
            assert!(r <= sw.r0.max(sw.r1) + 1.0, "never further than the strand allows");
            last_x = p.x;
        }
        assert!(landed && (p.x, p.y) == (700.0, 800.0));
    }

    #[test]
    fn a_held_spider_swings_under_the_cursor_and_settles() {
        let mut p = Pet::new(0.0, 0.0);
        p.set(State::Held);
        let mut most = 0f32;
        for _ in 0..240 {
            p.dangle(100.0, 50.0, 1.0 / 60.0, 3.0);
            most = most.max(p.x);
        }
        assert!(most > 105.0, "swings past the cursor, got {most}");
        assert!((p.x - 100.0).abs() < 2.0 && p.y == 50.0 + crate::sprite::FEET as f32 * 3.0);
    }

    #[test]
    fn a_jump_lands_on_its_point_and_a_fall_speeds_up() {
        let mut p = Pet::new(900.0, 1032.0);
        p.jump_to(1300.0, 880.0, 3.0);
        let mut top = p.y;
        let mut landed = false;
        for _ in 0..300 {
            p.t += 1.0 / 60.0;
            if p.fly(1.0 / 60.0, 3.0) {
                landed = true;
                break;
            }
            top = top.min(p.y);
        }
        assert!(landed && p.x == 1300.0 && p.y == 880.0);
        assert!(top < 880.0, "arcs above the landing point, top {top}");
        p.fall();
        let y0 = p.y;
        p.fly(0.1, 3.0);
        let d1 = p.y - y0;
        p.fly(0.1, 3.0);
        assert!(p.y - y0 > 2.5 * d1, "gravity accelerates");
    }

    #[test]
    fn blinks_breathes_and_hops_in_whole_pixels() {
        let mut p = Pet::new(900.0, 0.0);
        let mut frames = std::collections::HashSet::new();
        let mut blinks = 0;
        for i in 0..(60.0 * 5.4) as usize {
            p.clock = i as f32 / 60.0;
            let f = p.frame();
            blinks += (f.eyes == Eyes::Blink) as usize;
            frames.insert(f);
        }
        assert!(blinks > 5 && blinks < 15, "one short blink per cycle, got {blinks}");
        assert!(frames.len() >= 3, "breathing and blinking give distinct frames");
        p.set(State::Done);
        let lows: Vec<i8> = (0..48).map(|i| { p.t = i as f32 / 60.0; p.frame().rig }).collect();
        assert_eq!(*lows.iter().min().unwrap(), -4);
    }

    #[test]
    fn a_lively_pet_hops_to_its_target_and_ends_on_the_ground() {
        let mut p = Pet::new(500.0, 0.0);
        p.lively = true;
        p.walk_to(700.0);
        let mut rng = Rng::new(5);
        let (mut top, mut moved_on_ground) = (0f32, false);
        for _ in 0..600 {
            let (x, before) = (p.x, p.hop());
            p.step(1.0 / 60.0, FLOOR, 3.0, &mut rng);
            top = top.max(p.hop());
            moved_on_ground |= p.x != x && before == 0.0 && p.hop() == 0.0;
            if p.state == State::Idle {
                break;
            }
        }
        assert_eq!((p.x, p.state), (700.0, State::Idle));
        assert!(top > 6.5 && !moved_on_ground, "top {top}");
    }

    #[test]
    fn a_lively_pet_never_shows_a_strand_and_stays_while_held() {
        let mut p = Pet::new(500.0, 0.0);
        p.lively = true;
        for s in ALL.into_iter().chain([State::Air, State::Held]) {
            p.set(s);
            assert!(!p.frame().thread && p.state != State::Hang, "{s:?}");
        }
        p.walk_to(900.0);
        let mut rng = Rng::new(5);
        for _ in 0..60 {
            p.step(1.0 / 60.0, FLOOR, 3.0, &mut rng);
            p.hold();
        }
        let x = p.x;
        for _ in 0..1200 {
            p.step(1.0 / 60.0, FLOOR, 3.0, &mut rng);
            p.hold();
        }
        assert_eq!((p.x, p.state), (x, State::Idle));
    }

    #[test]
    fn an_act_is_played_to_its_end_and_only_by_a_lively_pet() {
        let mut p = Pet::new(500.0, 0.0);
        assert!(!p.perform(Act::Love));
        p.lively = true;
        assert!(p.perform(Act::Love) && p.frame().act == Act::Love);
        let mut rng = Rng::new(5);
        for _ in 0..180 {
            p.step(1.0 / 60.0, FLOOR, 3.0, &mut rng);
            assert_eq!((p.state, p.frame().act), (State::Idle, Act::Love));
        }
        for _ in 0..30 {
            p.step(1.0 / 60.0, FLOOR, 3.0, &mut rng);
        }
        assert_eq!(p.act, Act::None);
    }
}
