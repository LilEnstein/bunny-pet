use crate::custom::{self, Custom};
use crate::pet::{Floor, Pet, Rng, State};
use crate::skin::{self, Line};
use crate::sprite::{self, Act, Frame};
use crate::tune::Tune;
use block2::RcBlock;
use objc2::rc::Retained;
use objc2::runtime::{AnyObject, NSObject, NSObjectProtocol, Sel};
use objc2::{define_class, msg_send, sel, AnyThread, DefinedClass, MainThreadMarker, MainThreadOnly};
use objc2_app_kit::*;
use objc2_foundation::*;
use objc2_quartz_core::{kCAFilterNearest, CALayer, CATransaction};
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::path::PathBuf;
use std::time::{Duration, Instant};

const MAX_PETS: usize = 6;
const SIZES: (i32, i32) = (2, 7); // points per sprite pixel
const BUBBLE_SECS: f32 = 2.6;

/// One pet: its window, picture and bubble. Positions are in points from the top left of the main screen, y down.
pub struct Buddy {
    pub id: usize,
    pub pet: Pet,
    pub size: i32,
    pub custom: Custom,
    win: Retained<NSPanel>,
    layer: Retained<CALayer>,
    shown: Option<(u8, Frame)>,
    at: Option<(i32, i32)>,
    pub press: Option<((f64, f64), bool)>, // mouse down here, and whether it became a drag
    bubble: Option<(Retained<NSPanel>, Instant, f32)>, // since when and for how long
    pub hover: Option<Instant>,
    greeted: Option<Instant>,
}

pub struct App {
    pub mtm: MainThreadMarker,
    pub buddies: Vec<Buddy>,
    pictures: HashMap<(u8, Frame), Retained<NSImage>>,
    pub tune: Tune,
    rng: Rng,
    next_id: usize,
    last: Instant,
    start: Instant,
    limit: Option<f32>,
    demo: Option<usize>,
    pub hidden: bool,
    act_at: Instant,
    chat_at: Instant,
    said: &'static str,
    menu: Retained<NSMenu>,
    _status: Retained<NSStatusItem>,
    _target: Retained<Target>,
}

thread_local!(static APP: RefCell<Option<App>> = const { RefCell::new(None) });

/// Run with the app state. AppKit may call back in while we hold it (ordering a window, say): then nothing happens.
pub fn with(f: impl FnOnce(&mut App)) {
    APP.with(|c| {
        if let Ok(mut slot) = c.try_borrow_mut() {
            if let Some(a) = slot.as_mut() {
                f(a);
            }
        }
    });
}

// ---- views and the menu's target

struct PetIvars {
    id: Cell<usize>,
}
define_class!(
    #[unsafe(super(NSView))]
    #[thread_kind = MainThreadOnly]
    #[name = "BePetView"]
    #[ivars = PetIvars]
    struct PetView;

    impl PetView {
        #[unsafe(method(acceptsFirstMouse:))]
        fn accepts_first_mouse(&self, _e: Option<&NSEvent>) -> bool {
            true
        }
        #[unsafe(method(mouseDown:))]
        fn mouse_down(&self, e: &NSEvent) {
            let (id, twice) = (self.ivars().id.get(), e.clickCount() == 2);
            with(|a| a.mouse_down(id, twice));
        }
        #[unsafe(method(mouseDragged:))]
        fn mouse_dragged(&self, _e: &NSEvent) {
            let id = self.ivars().id.get();
            with(|a| a.mouse_dragged(id));
        }
        #[unsafe(method(mouseUp:))]
        fn mouse_up(&self, _e: &NSEvent) {
            let id = self.ivars().id.get();
            with(|a| a.mouse_up(id));
        }
    }
);

struct BubbleIvars {
    tail: Cell<f64>, // x of the tail's tip
}
define_class!(
    #[unsafe(super(NSView))]
    #[thread_kind = MainThreadOnly]
    #[name = "BePetBubble"]
    #[ivars = BubbleIvars]
    struct BubbleView;

    impl BubbleView {
        #[unsafe(method(drawRect:))]
        fn draw(&self, _dirty: NSRect) {
            // white comic bubble, dark outline, a tail at the bottom; AppKit's y points up
            let (b, tail, x) = (self.bounds().size, 9.0, self.ivars().tail.get());
            let (l, r, lo, hi, rad) = (1.5, b.width - 1.5, tail + 1.5, b.height - 1.5, 10.0);
            let p = NSBezierPath::bezierPath();
            let at = NSPoint::new;
            p.moveToPoint(at(x - 6.0, lo));
            p.lineToPoint(at(x - 2.0, 2.0));
            p.lineToPoint(at(x + 6.0, lo));
            p.appendBezierPathWithArcFromPoint_toPoint_radius(at(r, lo), at(r, hi), rad);
            p.appendBezierPathWithArcFromPoint_toPoint_radius(at(r, hi), at(l, hi), rad);
            p.appendBezierPathWithArcFromPoint_toPoint_radius(at(l, hi), at(l, lo), rad);
            p.appendBezierPathWithArcFromPoint_toPoint_radius(at(l, lo), at(x - 6.0, lo), rad);
            p.closePath();
            NSColor::whiteColor().setFill();
            p.fill();
            ink().setStroke();
            p.setLineWidth(2.0);
            p.stroke();
        }
    }
);

define_class!(
    #[unsafe(super(NSObject))]
    #[thread_kind = MainThreadOnly]
    #[name = "BePetTarget"]
    struct Target;

    unsafe impl NSObjectProtocol for Target {}

    impl Target {
        #[unsafe(method(add:))]
        fn add(&self, _s: Option<&AnyObject>) {
            with(|a| a.spawn(None));
        }
        #[unsafe(method(remove:))]
        fn remove(&self, _s: Option<&AnyObject>) {
            with(|a| {
                let last = a.buddies.len() - 1;
                a.remove(last);
            });
        }
        #[unsafe(method(bigger:))]
        fn bigger(&self, _s: Option<&AnyObject>) {
            with(|a| a.resize(1));
        }
        #[unsafe(method(smaller:))]
        fn smaller(&self, _s: Option<&AnyObject>) {
            with(|a| a.resize(-1));
        }
        #[unsafe(method(hide:))]
        fn hide(&self, _s: Option<&AnyObject>) {
            with(|a| a.hide());
        }
        #[unsafe(method(login:))]
        fn login(&self, _s: Option<&AnyObject>) {
            with(|a| a.toggle_login());
        }
        #[unsafe(method(quit:))]
        fn quit(&self, _s: Option<&AnyObject>) {
            NSApplication::sharedApplication(self.mtm()).terminate(None);
        }
        #[unsafe(method(menuNeedsUpdate:))]
        fn menu_needs_update(&self, menu: &NSMenu) {
            // ticks and wording follow the state each time the menu opens
            with(|a| {
                if let Some(i) = menu.itemWithTag(1) {
                    i.setTitle(&NSString::from_str(if a.hidden { "Hiện lại" } else { "Ẩn tạm" }));
                }
                if let Some(i) = menu.itemWithTag(2) {
                    i.setState(if login_file().is_some_and(|f| f.exists()) { NSControlStateValueOn } else { NSControlStateValueOff });
                }
            });
        }
    }

    unsafe impl NSMenuDelegate for Target {}
);

// ---- small helpers

fn ink() -> Retained<NSColor> {
    NSColor::colorWithSRGBRed_green_blue_alpha(0.23, 0.10, 0.16, 1.0)
}

/// Height of the main screen, to turn AppKit's y (up from its bottom) into ours (down from its top) and back.
pub fn main_height(mtm: MainThreadMarker) -> f64 {
    NSScreen::screens(mtm).firstObject().map_or(0.0, |s| s.frame().size.height)
}

pub fn cursor(mtm: MainThreadMarker) -> (f64, f64) {
    let p = NSEvent::mouseLocation();
    (p.x, main_height(mtm) - p.y)
}

/// Each screen as (left, right, top, line the pets stand on): the line is the Dock's top edge, or the screen's bottom.
pub fn floors(mtm: MainThreadMarker) -> Vec<(f64, f64, f64, f64)> {
    let h = main_height(mtm);
    // shortcut: pets use the whole width at the Dock's height; the Dock's own width needs Accessibility
    NSScreen::screens(mtm)
        .iter()
        .map(|s| {
            let (f, v) = (s.frame(), s.visibleFrame());
            (f.origin.x, f.origin.x + f.size.width, h - f.origin.y - f.size.height, h - v.origin.y)
        })
        .collect()
}

fn picture(px: &[u8], w: i32, h: i32) -> Option<Retained<NSImage>> {
    let rep = unsafe {
        NSBitmapImageRep::initWithBitmapDataPlanes_pixelsWide_pixelsHigh_bitsPerSample_samplesPerPixel_hasAlpha_isPlanar_colorSpaceName_bytesPerRow_bitsPerPixel(
            NSBitmapImageRep::alloc(), std::ptr::null_mut(), w as isize, h as isize, 8, 4, true, false, NSDeviceRGBColorSpace, (w * 4) as isize, 32,
        )
    }?;
    let data = rep.bitmapData();
    if data.is_null() {
        return None;
    }
    // the bitmap owns w*h*4 bytes of premultiplied RGBA; ours are BGRA
    let out = unsafe { std::slice::from_raw_parts_mut(data, (w * h * 4) as usize) };
    for (o, i) in out.chunks_mut(4).zip(px.chunks(4)) {
        o.copy_from_slice(&[i[2], i[1], i[0], i[3]]);
    }
    let img = NSImage::initWithSize(NSImage::alloc(), NSSize::new(w as f64, h as f64));
    img.addRepresentation(&rep);
    Some(img)
}

/// A clear, borderless panel that never takes the focus, on every desktop, above the Dock.
pub fn panel(mtm: MainThreadMarker, size: NSSize) -> Retained<NSPanel> {
    let win = NSPanel::initWithContentRect_styleMask_backing_defer(
        NSPanel::alloc(mtm), NSRect::new(NSPoint::new(0.0, 0.0), size),
        NSWindowStyleMask::Borderless | NSWindowStyleMask::NonactivatingPanel, NSBackingStoreType::Buffered, false,
    );
    unsafe { win.setReleasedWhenClosed(false) };
    win.setOpaque(false);
    win.setBackgroundColor(Some(&NSColor::clearColor()));
    win.setHasShadow(false);
    win.setHidesOnDeactivate(false);
    win.setLevel(NSStatusWindowLevel);
    win.setCollectionBehavior(NSWindowCollectionBehavior::CanJoinAllSpaces | NSWindowCollectionBehavior::Stationary | NSWindowCollectionBehavior::IgnoresCycle);
    win
}

/// ~/Library/LaunchAgents/<id>.plist starts the pet at sign-in; the menu makes and removes it.
fn login_file() -> Option<PathBuf> {
    Some(PathBuf::from(std::env::var_os("HOME")?).join("Library/LaunchAgents").join(format!("local.{}.plist", skin::ID.to_lowercase())))
}

impl Buddy {
    fn new(mtm: MainThreadMarker, id: usize, x: f32, y: f32, size: i32, menu: &NSMenu) -> Buddy {
        let s = NSSize::new((sprite::GW * size) as f64, (sprite::GH * size) as f64);
        let win = panel(mtm, s);
        let view = PetView::alloc(mtm).set_ivars(PetIvars { id: Cell::new(id) });
        let view: Retained<PetView> = unsafe { msg_send![super(view), initWithFrame: NSRect::new(NSPoint::new(0.0, 0.0), s)] };
        unsafe { view.setMenu(Some(menu)) }; // right click
        let layer = CALayer::new();
        layer.setMagnificationFilter(unsafe { kCAFilterNearest }); // crisp pixels at any size
        view.setLayer(Some(&layer));
        view.setWantsLayer(true);
        win.setContentView(Some(&view));
        let mut pet = Pet::new(x, y);
        pet.lively = skin::now().lively;
        Buddy { id, pet, size, win, layer, shown: None, custom: Custom::default(), at: None, press: None, bubble: None, hover: None, greeted: None }
    }

    fn close(&mut self) {
        self.win.close();
        if let Some((w, ..)) = self.bubble.take() {
            w.close();
        }
    }

    /// Top left of the picture, feet on the pet's own point.
    pub fn origin(&self) -> (f64, f64) {
        let s = self.size as f32;
        ((self.pet.x - sprite::GW as f32 * s / 2.0).round() as f64, (self.pet.y - (sprite::FEET as f32 + self.pet.hop()) * s).round() as f64)
    }

    pub fn say(&mut self, mtm: MainThreadMarker, text: &str) {
        if let Some((w, ..)) = self.bubble.take() {
            w.close();
        }
        let label = NSTextField::labelWithString(&NSString::from_str(&text.to_uppercase()), mtm);
        label.setFont(Some(&NSFont::systemFontOfSize_weight(13.0, unsafe { NSFontWeightHeavy })));
        label.setTextColor(Some(&ink()));
        label.sizeToFit();
        let t = label.frame().size;
        let size = NSSize::new((t.width + 24.0).ceil(), (t.height + 12.0 + 9.0).ceil());
        let win = panel(mtm, size);
        win.setIgnoresMouseEvents(true);
        let view = BubbleView::alloc(mtm).set_ivars(BubbleIvars { tail: Cell::new(size.width / 2.0) });
        let view: Retained<BubbleView> = unsafe { msg_send![super(view), initWithFrame: NSRect::new(NSPoint::new(0.0, 0.0), size)] };
        label.setFrameOrigin(NSPoint::new((size.width - t.width) / 2.0, 9.0 + 6.0));
        view.addSubview(&label);
        win.setContentView(Some(&view));
        win.setAlphaValue(0.0);
        self.bubble = Some((win, Instant::now(), BUBBLE_SECS + text.chars().count().saturating_sub(24) as f32 * 0.06));
    }

    /// Say a line, or the user's own sentence in its place, and play the line's act; true if the act is played.
    fn say_line(&mut self, mtm: MainThreadMarker, line: Line) -> bool {
        let own = self.custom.words.clone();
        self.say(mtm, if own.is_empty() { line.0 } else { &own });
        self.pet.perform(line.1)
    }

    fn free(&self) -> bool {
        self.bubble.is_none() && self.pet.act == Act::None && self.pet.hop() == 0.0 && matches!(self.pet.state, State::Idle | State::Walk)
    }
}

impl App {
    fn mouse_down(&mut self, id: usize, twice: bool) {
        let c = cursor(self.mtm);
        if twice {
            return self.spawn(Some(id));
        }
        if let Some(b) = self.buddies.iter_mut().find(|b| b.id == id) {
            b.press = Some((c, false));
        }
    }

    fn mouse_dragged(&mut self, id: usize) {
        let c = cursor(self.mtm);
        let Some(b) = self.buddies.iter_mut().find(|b| b.id == id) else { return };
        if let Some((p, false)) = b.press {
            if (c.0 - p.0).abs() + (c.1 - p.1).abs() > 5.0 {
                b.press = Some((p, true));
                (b.pet.vx, b.pet.vy) = (0.0, 0.0);
                b.pet.set(State::Held);
            }
        }
    }

    fn mouse_up(&mut self, id: usize) {
        let (mtm, unit) = (self.mtm, self.rng.unit());
        let Some(b) = self.buddies.iter_mut().find(|b| b.id == id) else { return };
        match b.press.take() {
            Some((_, true)) => {
                // let go: a throw keeps some of the swing
                let lim = 600.0 * b.size as f32;
                let (vx, vy) = (b.pet.vx.clamp(-lim, lim), b.pet.vy.clamp(-lim, lim));
                b.pet.fall();
                (b.pet.vx, b.pet.vy) = (vx * 0.6, vy * 0.6);
            }
            Some((_, false)) => {
                if !b.say_line(mtm, skin::pick(skin::now().poke, unit, "")) {
                    b.pet.poke();
                }
            }
            None => {}
        }
    }

    /// Another pet drops in from the top of the screen, near the one that was double-clicked.
    fn spawn(&mut self, near: Option<usize>) {
        let i = near.and_then(|id| self.buddies.iter().position(|b| b.id == id)).unwrap_or(0);
        if self.buddies.len() >= MAX_PETS {
            self.buddies[i].pet.poke();
            return self.buddies[i].say(self.mtm, skin::now().full);
        }
        let (x, size) = (self.buddies[i].pet.x, self.buddies[i].size);
        let all = floors(self.mtm);
        let Some(&(l, r, top, _)) = floor_at(&all, x) else { return };
        let half = (sprite::GW * size) as f32 / 2.0;
        let to = (x + (self.rng.unit() - 0.5) * 500.0).max(l as f32 + half).min(r as f32 - half);
        let mut b = Buddy::new(self.mtm, self.next_id, to, top as f32, size, &self.menu);
        self.next_id += 1;
        b.pet.fall();
        self.buddies.push(b);
        if self.hidden {
            self.hide();
        }
        self.save();
    }

    /// Put one away; the last one stays.
    pub fn remove(&mut self, i: usize) {
        if self.buddies.len() > 1 {
            self.buddies.remove(i).close();
            self.save();
        }
    }

    /// Everyone's colour and sentence, for the next start.
    pub fn save(&self) {
        let text = custom::save(self.buddies.iter().map(|b| &b.custom));
        unsafe { NSUserDefaults::standardUserDefaults().setObject_forKey(Some(&NSString::from_str(&text)), ns_string!("pets")) };
    }

    /// The pets of last time.
    fn restore(&mut self) {
        let text = NSUserDefaults::standardUserDefaults().stringForKey(ns_string!("pets")).map_or(String::new(), |s| s.to_string());
        for (i, c) in custom::load(&text).into_iter().take(MAX_PETS).enumerate() {
            if i > 0 {
                self.spawn(None);
            }
            if let Some(b) = self.buddies.get_mut(i) {
                b.custom = c;
            }
        }
        self.save();
    }

    fn resize(&mut self, by: i32) {
        let mtm = self.mtm;
        for (i, b) in self.buddies.iter_mut().enumerate() {
            let size = (b.size + by).clamp(SIZES.0, SIZES.1);
            let s = skin::now();
            let line = match (size != b.size, by > 0) {
                (true, true) => s.bigger,
                (true, false) => s.smaller,
                (false, true) => s.biggest,
                (false, false) => s.smallest,
            };
            b.size = size;
            b.win.setContentSize(NSSize::new((sprite::GW * size) as f64, (sprite::GH * size) as f64));
            b.at = None;
            if i == 0 {
                b.say(mtm, line);
            }
        }
    }

    fn hide(&mut self) {
        self.hidden = !self.hidden;
        for b in &mut self.buddies {
            if self.hidden {
                b.win.orderOut(None);
                if let Some((w, ..)) = b.bubble.take() {
                    w.close();
                }
            }
            b.at = None; // shown again by the next tick
        }
    }

    fn toggle_login(&mut self) {
        let (Some(file), Ok(me)) = (login_file(), std::env::current_exe()) else { return };
        let me = me.to_string_lossy().into_owned();
        let done = if file.exists() {
            std::fs::remove_file(&file).map(|_| "Vậy em không tự dậy nữa nha")
        } else if me.contains("/AppTranslocation/") || me.starts_with("/Volumes/") {
            // macOS runs a freshly downloaded app from a throwaway place: that path would be dead after a restart
            Ok("Kéo em vào Applications trước nha!")
        } else {
            let me = me.replace('&', "&amp;").replace('<', "&lt;");
            let id = format!("local.{}", skin::ID.to_lowercase());
            let text = format!(
                "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<!DOCTYPE plist PUBLIC \"-//Apple//DTD PLIST 1.0//EN\" \"http://www.apple.com/DTDs/PropertyList-1.0.dtd\">\n<plist version=\"1.0\"><dict><key>Label</key><string>{id}</string><key>ProgramArguments</key><array><string>{me}</string></array><key>RunAtLoad</key><true/></dict></plist>\n"
            );
            file.parent().map_or(Ok(()), std::fs::create_dir_all).and_then(|_| std::fs::write(&file, text)).map(|_| "Mở máy là em có mặt liền!")
        };
        let mtm = self.mtm;
        self.buddies[0].say(mtm, done.unwrap_or("Hức, em làm không được…"));
    }

    fn tick(&mut self) {
        let dt = self.last.elapsed().as_secs_f32().min(0.1);
        let busy = self.buddies.iter().any(|b| b.pet.busy() || b.bubble.is_some());
        // at rest 20 pictures a second are plenty
        if self.hidden || (!busy && dt < 0.05) {
            return;
        }
        self.last = Instant::now();
        if self.limit.is_some_and(|s| self.start.elapsed().as_secs_f32() >= s) {
            NSApplication::sharedApplication(self.mtm).terminate(None);
        }
        if self.demo.is_some() {
            self.play_demo();
        } else {
            self.chat();
        }
        let (mtm, all, c, h) = (self.mtm, floors(self.mtm), cursor(self.mtm), main_height(self.mtm));
        CATransaction::begin();
        CATransaction::setDisableActions(true); // no fades between pictures
        for b in &mut self.buddies {
            if self.tune.busy_with(b.id) {
                b.pet.hold();
            }
            let s = b.size as f32;
            let Some(&(l, r, _, line)) = floor_at(&all, b.pet.x) else { continue };
            let half = sprite::GW as f32 * s / 2.0;
            match b.pet.state {
                State::Held => {
                    b.pet.t += dt;
                    b.pet.dangle(c.0 as f32, c.1 as f32, dt, s);
                }
                State::Air => {
                    b.pet.step(dt, Floor { x0: b.pet.x, x1: b.pet.x, y: b.pet.y }, s, &mut self.rng);
                    b.pet.fly(dt, s);
                    b.pet.x = b.pet.x.max(l as f32 + half).min(r as f32 - half);
                    if b.pet.y >= line as f32 {
                        b.pet.land(line as f32);
                    }
                }
                _ => {
                    b.pet.step(dt, Floor { x0: l as f32 + half, x1: (r as f32 - half).max(l as f32 + half), y: line as f32 }, s, &mut self.rng);
                    b.pet.bored = false; // no other perches to jump to here
                }
            }
            // eyes toward the cursor, one sprite pixel at most
            let (ox, oy) = b.origin();
            let (dx, dy) = (c.0 as f32 - b.pet.x, c.1 as f32 - (oy as f32 + 24.0 * s));
            let d = dx.hypot(dy);
            b.pet.look = if d < 14.0 * s { (0, 0) } else { ((dx / d).round() as i8, (dy / d).round() as i8) };
            // the cursor rests on it: hello, at most every 30 s
            if d < 10.0 * s {
                let since = *b.hover.get_or_insert_with(Instant::now);
                if since.elapsed().as_secs_f32() > 0.4 && b.greeted.is_none_or(|g| g.elapsed().as_secs() >= 30) && b.free() && b.press.is_none() {
                    b.greeted = Some(Instant::now());
                    b.say_line(mtm, skin::now().hello);
                }
            } else {
                b.hover = None;
            }
            // picture
            let f = b.pet.frame();
            let hue = b.custom.hue;
            if b.shown != Some((hue, f)) {
                let img = self.pictures.entry((hue, f)).or_insert_with(|| {
                    // one point per pixel of the art; the layer enlarges it
                    let n = skin::now().fine;
                    picture(&sprite::render(skin::now(), f, hue, n), sprite::GW * n, sprite::GH * n).unwrap_or_else(|| NSImage::new())
                });
                let img: &AnyObject = img;
                unsafe { b.layer.setContents(Some(img)) };
                b.shown = Some((hue, f));
            }
            let at = (ox as i32, oy as i32);
            if b.at != Some(at) {
                let first = b.at.is_none();
                b.at = Some(at);
                b.win.setFrameTopLeftPoint(NSPoint::new(ox, h - oy));
                if first {
                    b.win.orderFrontRegardless();
                }
            }
            // bubble: pops in, follows, fades
            if let Some((w, born, secs)) = b.bubble.as_ref() {
                let secs = *secs;
                let t = born.elapsed().as_secs_f32();
                if t > secs {
                    w.close();
                    b.bubble = None;
                } else {
                    let size = w.frame().size;
                    // over the head, or to the side away from the open panel
                    let want = b.pet.x as f64 - match self.tune.side(b.id) {
                        Some(true) => size.width - 22.0,
                        Some(false) => 22.0,
                        None => size.width / 2.0,
                    };
                    let x = want.max(l + 4.0).min((r - size.width - 4.0).max(l + 4.0));
                    if let Some(v) = w.contentView().and_then(|v| v.downcast::<BubbleView>().ok()) {
                        let tail = (b.pet.x as f64 - x).max(18.0).min(size.width - 18.0);
                        if (v.ivars().tail.replace(tail) - tail).abs() > 0.5 {
                            v.setNeedsDisplay(true);
                        }
                    }
                    let top = oy + (skin::now().top * b.size) as f64 - size.height;
                    w.setFrameTopLeftPoint(NSPoint::new(x, h - top));
                    w.setAlphaValue((t / 0.12).min((secs - t) / 0.25).clamp(0.0, 1.0) as f64);
                    if !w.isVisible() {
                        w.orderFrontRegardless();
                    }
                }
            }
        }
        CATransaction::commit();
        self.hover_button();
        // pictures of colours nobody wears any more
        if self.pictures.len() > 600 {
            let worn: Vec<u8> = self.buddies.iter().map(|b| b.custom.hue).collect();
            self.pictures.retain(|k, _| worn.contains(&k.0));
        }
    }

    /// Now and then an act without a word, and every minute or two a line. Full-screen apps have their own
    /// desktop, where these windows do not go, so films and games are left alone.
    fn chat(&mut self) {
        let now = Instant::now();
        let (talk, act) = (now >= self.chat_at, skin::now().lively && now >= self.act_at);
        if !talk && !act {
            return;
        }
        self.act_at = now + Duration::from_secs_f32(9.0 + self.rng.unit() * 12.0);
        let i = (self.rng.unit() * self.buddies.len() as f32) as usize % self.buddies.len();
        let line = skin::pick(skin::now().chat, self.rng.unit(), self.said);
        let (mtm, b) = (self.mtm, &mut self.buddies[i]);
        if talk {
            self.chat_at = now + Duration::from_secs_f32(45.0 + self.rng.unit() * 60.0);
            if b.free() {
                self.said = line.0;
                b.say_line(mtm, line);
            }
        } else if b.free() {
            b.pet.perform(line.1);
        }
    }

    /// Every line of the chat in turn, one after the other.
    fn play_demo(&mut self) {
        let (mtm, chat) = (self.mtm, skin::now().chat);
        let Some(i) = self.demo else { return };
        if self.buddies[0].free() {
            println!("{:.1}s line {}: {:?}", self.start.elapsed().as_secs_f32(), i, chat[i % chat.len()].1);
            self.buddies[0].say_line(mtm, chat[i % chat.len()]);
            self.demo = Some(i + 1);
        }
    }
}

/// The screen a pet is on, or the nearest one if its screen was unplugged.
pub fn floor_at(all: &[(f64, f64, f64, f64)], x: f32) -> Option<&(f64, f64, f64, f64)> {
    let far = |f: &(f64, f64, f64, f64)| (f.0 - x as f64).max(x as f64 - f.1).max(0.0);
    all.iter().min_by(|a, b| far(a).total_cmp(&far(b)))
}

fn build_menu(mtm: MainThreadMarker, target: &Target) -> Retained<NSMenu> {
    let menu = NSMenu::new(mtm);
    let add = |title: &str, action: Sel, tag: isize| {
        let item = unsafe { NSMenuItem::initWithTitle_action_keyEquivalent(NSMenuItem::alloc(mtm), &NSString::from_str(title), Some(action), ns_string!("")) };
        unsafe { item.setTarget(Some(target)) };
        item.setTag(tag);
        menu.addItem(&item);
    };
    let s = skin::now();
    add(s.add, sel!(add:), 0);
    add("Cất bớt một bạn", sel!(remove:), 0);
    menu.addItem(&NSMenuItem::separatorItem(mtm));
    add("To lên", sel!(bigger:), 0);
    add("Nhỏ lại", sel!(smaller:), 0);
    menu.addItem(&NSMenuItem::separatorItem(mtm));
    add("Ẩn tạm", sel!(hide:), 1);
    add("Tự chạy khi mở máy", sel!(login:), 2);
    menu.addItem(&NSMenuItem::separatorItem(mtm));
    add(&format!("Tắt {}", skin::APP), sel!(quit:), 0);
    menu.setDelegate(Some(objc2::runtime::ProtocolObject::from_ref(target)));
    menu
}

/// Never seen, as the app has no menu bar of its own, but it makes Cmd+C, V, X, A and Z work in the text field.
fn edit_menu(mtm: MainThreadMarker) -> Retained<NSMenu> {
    let (bar, edit, top) = (NSMenu::new(mtm), NSMenu::new(mtm), NSMenuItem::new(mtm));
    for (title, action, key) in [("Undo", sel!(undo:), "z"), ("Cut", sel!(cut:), "x"), ("Copy", sel!(copy:), "c"), ("Paste", sel!(paste:), "v"), ("Select All", sel!(selectAll:), "a")] {
        unsafe { edit.addItemWithTitle_action_keyEquivalent(&NSString::from_str(title), Some(action), &NSString::from_str(key)) };
    }
    top.setSubmenu(Some(&edit));
    bar.addItem(&top);
    bar
}

/// The face for the menu bar.
fn face() -> Option<Retained<NSImage>> {
    let skin = skin::now();
    let (x0, y0, side) = skin.face;
    let art = sprite::render(skin, Frame::REST, 0, skin.fine);
    let mut px = Vec::new();
    // each pixel twice, so it stays crisp when the bar shrinks it
    for y in 0..side * 2 {
        for x in 0..side * 2 {
            let at = (((y0 + y / 2) * sprite::GW * skin.fine + x0 + x / 2) * 4) as usize;
            px.extend_from_slice(&art[at..at + 4]);
        }
    }
    let img = picture(&px, side * 2, side * 2)?;
    img.setSize(NSSize::new(18.0, 18.0));
    Some(img)
}

pub fn run() {
    let mtm = MainThreadMarker::new().expect("main thread");
    let args: Vec<String> = std::env::args().collect();
    let app = NSApplication::sharedApplication(mtm);
    app.setActivationPolicy(NSApplicationActivationPolicy::Accessory); // no Dock icon
    let target: Retained<Target> = unsafe { msg_send![super(Target::alloc(mtm).set_ivars(())), init] };
    let menu = build_menu(mtm, &target);
    let status = NSStatusBar::systemStatusBar().statusItemWithLength(NSSquareStatusItemLength);
    if let Some(button) = status.button(mtm) {
        button.setImage(face().as_deref());
        button.setToolTip(Some(&NSString::from_str(skin::APP)));
        button.setAccessibilityLabel(Some(&NSString::from_str(skin::APP)));
    }
    status.setMenu(Some(&menu));

    let all = floors(mtm);
    let (l, r, _, line) = all.first().copied().unwrap_or((0.0, 1280.0, 0.0, 700.0));
    let first = Buddy::new(mtm, 0, (l + (r - l) * 0.62) as f32, line as f32, 3, &menu);
    let seed = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(1, |d| d.as_nanos() as u64);
    let now = Instant::now();
    println!("start: {} screens, floor {line}, x {l}..{r}", all.len());
    APP.with(|c| {
        *c.borrow_mut() = Some(App {
            mtm,
            buddies: vec![first],
            pictures: HashMap::new(),
            tune: Tune::new(mtm),
            rng: Rng::new(seed),
            next_id: 1,
            last: now,
            start: now,
            limit: args.iter().position(|a| a == "--seconds").and_then(|i| args.get(i + 1)?.parse().ok()),
            demo: args.iter().any(|a| a == "--demo").then_some(0),
            hidden: false,
            act_at: now + Duration::from_secs(6),
            chat_at: now + Duration::from_secs(12),
            said: "",
            menu,
            _status: status,
            _target: target,
        })
    });
    if !args.iter().any(|a| a == "--demo") {
        with(|a| a.restore());
    }
    app.setMainMenu(Some(&edit_menu(mtm)));
    let block = RcBlock::new(|_: std::ptr::NonNull<NSTimer>| with(|a| a.tick()));
    let timer = unsafe { NSTimer::timerWithTimeInterval_repeats_block(1.0 / 60.0, true, &block) };
    // common modes: it keeps moving while a menu is open
    unsafe { NSRunLoop::currentRunLoop().addTimer_forMode(&timer, NSRunLoopCommonModes) };
    app.run();
}
