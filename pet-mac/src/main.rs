//! The desktop pet on macOS, the small version: it lives on the bottom edge of the screen (on the Dock's line).
//! The pet itself, its art and its lines are the Windows app's own files; this file is only windows, mouse and menu.
//! It asks for no permissions: no Accessibility, no keyboard, no screen recording.
//!
//! `--demo` plays every act in turn, `--seconds N` quits after N seconds.
#[path = "../../pet-app/src/custom.rs"]
mod custom;
#[path = "../../pet-app/src/pet.rs"]
#[allow(dead_code)] // swings and perches are Windows only
mod pet;
#[path = "../../pet-app/src/skin.rs"]
#[allow(dead_code)]
mod skin;
#[path = "../../pet-app/src/sprite.rs"]
#[allow(dead_code)]
mod sprite;

#[cfg(target_os = "macos")]
mod mac;
#[cfg(target_os = "macos")]
mod tune;

fn main() {
    #[cfg(target_os = "macos")]
    mac::run();
}
