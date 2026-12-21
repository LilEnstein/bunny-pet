//! The button beside a pet under the cursor, and the small panel it opens: colour, own sentence, put away.
//! Same thing as pet-app/src/tune.rs, with AppKit's own controls.
use crate::custom;
use crate::mac::{self, cursor, floor_at, floors, main_height, with, App};
use crate::pet::State;
use crate::skin;
use objc2::rc::Retained;
use objc2::runtime::{AnyObject, NSObject, NSObjectProtocol, ProtocolObject};
use objc2::{define_class, msg_send, sel, DefinedClass, MainThreadMarker, MainThreadOnly};
use objc2_app_kit::*;
use objc2_foundation::*;
use std::cell::Cell;
use std::time::Instant;

const SIDE: f64 = 28.0;
const LINGER: f32 = 0.7; // seconds the button waits for the cursor to come over
const SETTLE: f32 = 0.6; // seconds without a change before it is saved and said
const W: f64 = 280.0;
const PAD: f64 = 16.0;

struct Open {
    win: Retained<NSPanel>,
    pet: usize,
    right: bool, // of the pet
    slider: Retained<NSSlider>,
    words: Retained<NSTextField>,
    changed: Option<Instant>,
    say: bool,
}

pub struct Tune {
    button: Retained<NSPanel>,
    on: usize,             // the pet the button belongs to
    seen: Option<Instant>, // the cursor was last on the pet or the button; None = hidden
    open: Option<Open>,
    hands: Retained<Hands>,
}

define_class!(
    /// Receives the controls' actions.
    #[unsafe(super(NSObject))]
    #[thread_kind = MainThreadOnly]
    #[name = "BePetHands"]
    struct Hands;

    unsafe impl NSObjectProtocol for Hands {}

    impl Hands {
        #[unsafe(method(open:))]
        fn open(&self, _s: Option<&AnyObject>) {
            with(|a| a.open_panel());
        }
        #[unsafe(method(colour:))]
        fn colour(&self, s: &NSSlider) {
            let hue = s.doubleValue().round() as u8;
            with(|a| a.set_hue(hue));
        }
        #[unsafe(method(enter:))]
        fn enter(&self, _s: Option<&AnyObject>) {
            with(|a| {
                if let Some(o) = a.tune.open.as_mut() {
                    o.say = true;
                }
                a.settle(true);
            });
        }
        #[unsafe(method(putAway:))]
        fn put_away(&self, _s: Option<&AnyObject>) {
            let mut win = None;
            with(|a| {
                let Some(o) = a.tune.open.take() else { return };
                if let Some(i) = a.buddies.iter().position(|b| b.id == o.pet) {
                    a.remove(i);
                }
                win = Some(o.win);
            });
            if let Some(w) = win {
                w.close(); // outside `with`: closing calls back into this class
            }
        }
        #[unsafe(method(cancel:))]
        fn cancel(&self, _s: Option<&AnyObject>) {
            close_panel();
        }
    }

    unsafe impl NSControlTextEditingDelegate for Hands {
        #[unsafe(method(controlTextDidChange:))]
        fn text_changed(&self, _n: &NSNotification) {
            with(|a| {
                let Some(o) = a.tune.open.as_mut() else { return };
                let words = custom::clean(&o.words.stringValue().to_string());
                (o.changed, o.say) = (Some(Instant::now()), true);
                let pet = o.pet;
                if let Some(b) = a.buddies.iter_mut().find(|b| b.id == pet) {
                    b.custom.words = words;
                }
            });
        }
        #[unsafe(method(control:textView:doCommandBySelector:))]
        fn command(&self, _c: &NSControl, _t: &NSTextView, what: objc2::runtime::Sel) -> bool {
            let esc = what == sel!(cancelOperation:);
            if esc {
                close_panel();
            }
            esc
        }
    }

    unsafe impl NSTextFieldDelegate for Hands {}

    unsafe impl NSWindowDelegate for Hands {
        // a click anywhere else closes it
        #[unsafe(method(windowDidResignKey:))]
        fn resigned(&self, _n: &NSNotification) {
            close_panel();
        }
        #[unsafe(method(windowWillClose:))]
        fn closing(&self, _n: &NSNotification) {
            with(|a| {
                a.settle(false);
                a.tune.open = None;
            });
        }
    }
);

fn close_panel() {
    let mut win = None;
    with(|a| win = a.tune.open.as_ref().map(|o| o.win.clone()));
    if let Some(w) = win {
        w.close();
    }
}

struct WheelIvars {
    left: Cell<f64>, // of a trackpad's fine steps
}
define_class!(
    /// The panel's background: the wheel anywhere on it turns the colour.
    #[unsafe(super(NSView))]
    #[thread_kind = MainThreadOnly]
    #[name = "BePetWheel"]
    #[ivars = WheelIvars]
    struct Wheel;

    impl Wheel {
        #[unsafe(method(scrollWheel:))]
        fn wheel(&self, e: &NSEvent) {
            let dy = e.scrollingDeltaY();
            let by = if e.hasPreciseScrollingDeltas() {
                let sum = self.ivars().left.get() + dy / 8.0;
                self.ivars().left.set(sum.fract());
                sum.trunc() as i32
            } else if dy == 0.0 {
                0
            } else {
                dy.signum() as i32
            };
            if by != 0 {
                with(|a| {
                    let Some(hue) = a.tune.open.as_ref().map(|o| o.slider.doubleValue().round() as u8) else { return };
                    a.set_hue(custom::turn(hue, by));
                });
            }
        }
    }
);

define_class!(
    /// A slider that leaves the wheel to the panel.
    #[unsafe(super(NSSlider))]
    #[thread_kind = MainThreadOnly]
    #[name = "BePetSlider"]
    struct HueSlider;

    impl HueSlider {
        #[unsafe(method(scrollWheel:))]
        fn wheel(&self, e: &NSEvent) {
            if let Some(v) = unsafe { self.superview() } {
                v.scrollWheel(e);
            }
        }
    }
);

define_class!(
    /// Draws the bar in the pet's colour turned all the way round, and the thumb in the chosen one.
    #[unsafe(super(NSSliderCell))]
    #[thread_kind = MainThreadOnly]
    #[name = "BePetSliderCell"]
    struct HueCell;

    impl HueCell {
        #[unsafe(method(drawBarInside:flipped:))]
        fn bar(&self, r: NSRect, _flipped: bool) {
            let bar = NSRect::new(NSPoint::new(r.origin.x, r.origin.y + r.size.height / 2.0 - 4.0), NSSize::new(r.size.width, 8.0));
            let colours: Vec<_> = (0..custom::HUES).map(|k| swatch(k as f64)).collect();
            let gradient = NSGradient::initWithColors(objc2::AnyThread::alloc(), &NSArray::from_retained_slice(&colours));
            if let Some(g) = gradient {
                g.drawInBezierPath_angle(&NSBezierPath::bezierPathWithRoundedRect_xRadius_yRadius(bar, 4.0, 4.0), 0.0);
            }
        }
        #[unsafe(method(drawKnob:))]
        fn knob(&self, r: NSRect) {
            let (cx, cy) = (r.origin.x + r.size.width / 2.0, r.origin.y + r.size.height / 2.0);
            let hue = self.doubleValue().round();
            for (rad, c) in [(10.0, NSColor::secondaryLabelColor()), (8.5, NSColor::whiteColor()), (6.0, swatch(hue))] {
                c.setFill();
                NSBezierPath::bezierPathWithOvalInRect(NSRect::new(NSPoint::new(cx - rad, cy - rad), NSSize::new(2.0 * rad, 2.0 * rad))).fill();
            }
        }
    }
);

/// The pet's main colour turned `k` stops.
fn swatch(k: f64) -> Retained<NSColor> {
    let turn = (skin::now().hue as f64 / 360.0 + k / custom::HUES as f64).fract();
    NSColor::colorWithHue_saturation_brightness_alpha(turn, 0.55, 1.0, 1.0)
}

fn symbol(name: &str, label: &str) -> Option<Retained<NSImage>> {
    NSImage::imageWithSystemSymbolName_accessibilityDescription(&NSString::from_str(name), Some(&NSString::from_str(label)))
}

fn rect(x: f64, y: f64, w: f64, h: f64) -> NSRect {
    NSRect::new(NSPoint::new(x, y), NSSize::new(w, h))
}

impl Tune {
    pub fn new(mtm: MainThreadMarker) -> Tune {
        let hands: Retained<Hands> = unsafe { msg_send![super(Hands::alloc(mtm).set_ivars(())), init] };
        let button = mac::panel(mtm, NSSize::new(SIDE, SIDE));
        let disc = NSBox::initWithFrame(NSBox::alloc(mtm), rect(0.0, 0.0, SIDE, SIDE));
        disc.setBoxType(NSBoxType::Custom);
        disc.setTitlePosition(NSTitlePosition::NoTitle);
        disc.setCornerRadius(SIDE / 2.0);
        disc.setFillColor(&NSColor::windowBackgroundColor());
        disc.setBorderColor(&NSColor::tertiaryLabelColor());
        disc.setContentViewMargins(NSSize::new(0.0, 0.0));
        let b = NSButton::initWithFrame(NSButton::alloc(mtm), rect(0.0, 0.0, SIDE, SIDE));
        b.setBordered(false);
        b.setImage(symbol("slider.horizontal.3", "Chỉnh màu và câu nói").as_deref());
        b.setImagePosition(NSCellImagePosition::ImageOnly);
        b.setToolTip(Some(ns_string!("Chỉnh màu và câu nói")));
        unsafe {
            b.setTarget(Some(&hands));
            b.setAction(Some(sel!(open:)));
        }
        let all = NSView::initWithFrame(NSView::alloc(mtm), rect(0.0, 0.0, SIDE, SIDE));
        all.addSubview(&disc);
        all.addSubview(&b);
        button.setContentView(Some(&all));
        Tune { button, on: 0, seen: None, open: None, hands }
    }

    /// Which side of this pet its open panel is on: true = right.
    pub fn side(&self, id: usize) -> Option<bool> {
        self.open.as_ref().filter(|o| o.pet == id).map(|o| o.right)
    }

    /// Is the user at this pet's button or panel? Then it should not walk off.
    pub fn busy_with(&self, id: usize) -> bool {
        (self.seen.is_some() && self.on == id) || self.open.as_ref().is_some_and(|o| o.pet == id)
    }
}

impl App {
    /// Show, follow and hide the button; save the panel's changes once they settle.
    pub fn hover_button(&mut self) {
        if self.tune.open.as_ref().is_some_and(|o| o.changed.is_some_and(|c| c.elapsed().as_secs_f32() > SETTLE)) {
            self.settle(true);
        }
        let (c, h) = (cursor(self.mtm), main_height(self.mtm));
        let free = |b: &&mac::Buddy| b.press.is_none() && b.pet.state != State::Held;
        let f = self.tune.button.frame();
        let over = self.tune.seen.is_some() && c.0 >= f.origin.x && c.0 <= f.origin.x + SIDE && h - c.1 >= f.origin.y && h - c.1 <= f.origin.y + SIDE;
        if over {
            self.tune.seen = Some(Instant::now());
        } else if let Some(b) = self.buddies.iter().filter(free).find(|b| b.hover.is_some_and(|t| t.elapsed().as_millis() > 150)) {
            (self.tune.on, self.tune.seen) = (b.id, Some(Instant::now()));
        }
        let Some(seen) = self.tune.seen else { return };
        let pet = self.buddies.iter().filter(free).find(|b| b.id == self.tune.on);
        let Some(b) = pet.filter(|_| !self.hidden && self.tune.open.is_none() && seen.elapsed().as_secs_f32() < LINGER) else {
            self.tune.seen = None;
            return self.tune.button.orderOut(None);
        };
        // beside the head, on the other side when the screen ends
        let (ox, oy) = b.origin();
        let s = b.size as f64;
        let all = floors(self.mtm);
        let right = floor_at(&all, b.pet.x).map_or(f64::MAX, |f| f.1);
        let x = if ox + 31.0 * s + SIDE > right { ox + 8.0 * s - SIDE } else { ox + 31.0 * s };
        self.tune.button.setFrameTopLeftPoint(NSPoint::new(x, h - (oy + 12.0 * s - SIDE / 2.0)));
        if !self.tune.button.isVisible() {
            self.tune.button.orderFrontRegardless();
        }
    }

    fn set_hue(&mut self, hue: u8) {
        let Some(o) = self.tune.open.as_mut() else { return };
        o.slider.setDoubleValue(hue as f64);
        o.changed = Some(Instant::now());
        let pet = o.pet;
        if let Some(b) = self.buddies.iter_mut().find(|b| b.id == pet) {
            b.custom.hue = hue;
        }
    }

    /// Save what was changed and let the pet say its new sentence.
    fn settle(&mut self, speak: bool) {
        let mtm = self.mtm;
        let Some(o) = self.tune.open.as_mut() else { return };
        o.changed = None;
        let (say, pet) = (std::mem::take(&mut o.say) && speak, o.pet);
        if let Some(b) = self.buddies.iter_mut().find(|b| b.id == pet) {
            let own = b.custom.words.clone();
            if say && !own.is_empty() {
                b.say(mtm, &own);
            }
        }
        self.save();
    }

    fn open_panel(&mut self) {
        let (mtm, id) = (self.mtm, self.tune.on);
        let Some(b) = self.buddies.iter().find(|b| b.id == id) else { return };
        if self.tune.open.is_some() {
            return;
        }
        let hands = &self.tune.hands;
        let h = 224.0;
        let style = NSWindowStyleMask::Titled | NSWindowStyleMask::Closable | NSWindowStyleMask::UtilityWindow | NSWindowStyleMask::NonactivatingPanel;
        let win = NSPanel::initWithContentRect_styleMask_backing_defer(NSPanel::alloc(mtm), rect(0.0, 0.0, W, h), style, NSBackingStoreType::Buffered, false);
        unsafe { win.setReleasedWhenClosed(false) };
        win.setTitle(&NSString::from_str(skin::now().name));
        win.setLevel(NSStatusWindowLevel);
        win.setHidesOnDeactivate(false);
        win.setCollectionBehavior(NSWindowCollectionBehavior::CanJoinAllSpaces);
        win.setDelegate(Some(ProtocolObject::from_ref(&**hands)));

        let view = Wheel::alloc(mtm).set_ivars(WheelIvars { left: Cell::new(0.0) });
        let view: Retained<Wheel> = unsafe { msg_send![super(view), initWithFrame: rect(0.0, 0.0, W, h)] };
        let wide = W - 2.0 * PAD;
        // AppKit's y points up; `top` counts down from the top of the panel
        let label = |text: &str, small: bool, top: f64| {
            let l = NSTextField::labelWithString(&NSString::from_str(text), mtm);
            if small {
                l.setFont(Some(&NSFont::systemFontOfSize(NSFont::smallSystemFontSize())));
                l.setTextColor(Some(&NSColor::secondaryLabelColor()));
            }
            l.setFrame(rect(PAD - 2.0, h - top - 18.0, wide + 4.0, 18.0));
            view.addSubview(&l);
            l
        };
        let colour = label("Màu", false, 12.0);
        label("Lăn chuột để đổi", true, 12.0).setAlignment(NSTextAlignment::Right);
        let slider: Retained<HueSlider> = unsafe { msg_send![HueSlider::alloc(mtm), initWithFrame: rect(PAD, h - 64.0, wide, 28.0)] };
        let cell: Retained<HueCell> = unsafe { msg_send![HueCell::alloc(mtm), init] };
        slider.setCell(Some(&cell));
        slider.setMinValue(0.0);
        slider.setMaxValue(custom::HUES as f64 - 1.0);
        slider.setDoubleValue(b.custom.hue as f64);
        slider.setContinuous(true);
        slider.setAccessibilityLabel(Some(ns_string!("Màu")));
        unsafe {
            slider.setTarget(Some(hands));
            slider.setAction(Some(sel!(colour:)));
        }
        view.addSubview(&slider);
        label("Câu nói riêng", false, 76.0);
        let words = NSTextField::textFieldWithString(&NSString::from_str(&b.custom.words), mtm);
        words.setFrame(rect(PAD, h - 126.0, wide, 26.0));
        words.setBezelStyle(NSTextFieldBezelStyle::RoundedBezel);
        words.setPlaceholderString(Some(ns_string!("Nhớ uống nước nha!")));
        words.setAccessibilityLabel(Some(ns_string!("Câu nói riêng")));
        unsafe {
            words.setDelegate(Some(ProtocolObject::from_ref(&**hands)));
            words.setTarget(Some(hands));
            words.setAction(Some(sel!(enter:)));
        }
        if let Some(c) = words.cell() {
            c.setSendsActionOnEndEditing(false);
            c.setScrollable(true);
        }
        view.addSubview(&words);
        label("Để trống thì dùng câu có sẵn.", true, 132.0);
        let alone = self.buddies.len() < 2; // the last one stays
        let away = NSButton::initWithFrame(NSButton::alloc(mtm), rect(PAD - 2.0, h - 204.0, wide + 4.0, 32.0));
        away.setBezelStyle(NSBezelStyle::Push);
        away.setTitle(&NSString::from_str(if alone { "Còn một bạn thôi, giữ lại nhé" } else { skin::now().remove }));
        away.setImage(symbol("trash", "Cất").as_deref());
        away.setImagePosition(NSCellImagePosition::ImageLeading);
        away.setHasDestructiveAction(true);
        away.setContentTintColor(Some(&NSColor::systemRedColor()));
        away.setEnabled(!alone);
        unsafe {
            away.setTarget(Some(hands));
            away.setAction(Some(sel!(putAway:)));
        }
        view.addSubview(&away);
        let _ = colour;
        win.setContentView(Some(&view));

        // beside the pet, feet level, inside the screen
        let size = win.frame().size;
        let all = floors(mtm);
        let Some(&(l, r, top, line)) = floor_at(&all, b.pet.x) else { return };
        let reach = 14.0 * b.size as f64 + 8.0;
        let px = b.pet.x as f64;
        let x = if px + reach + size.width <= r { px + reach } else { px - reach - size.width };
        let y = (b.pet.y as f64 - size.height).min(line - size.height - 8.0).max(top + 32.0);
        win.setFrameTopLeftPoint(NSPoint::new(x.max(l + 8.0), main_height(mtm) - y));
        let slider: Retained<NSSlider> = slider.into_super();
        self.tune.open = Some(Open { win: win.clone(), pet: id, right: x > px, slider, words: words.clone(), changed: None, say: false });
        self.tune.seen = None;
        self.tune.button.orderOut(None);
        win.makeKeyAndOrderFront(None);
        win.makeFirstResponder(Some(&words));
    }
}
