mod bunny;
mod cat;
mod dog;
mod frog;
mod owl;
pub(crate) mod primitives;
mod scene_helpers;

use objc2::rc::Retained;
use objc2::AnyThread;
use objc2_app_kit::{NSBezierPath, NSGraphicsContext, NSImage};
use objc2_foundation::{NSRect, NSSize};

use primitives::srgb;

/// Selectable animated avatar shown in blink cues, look-away breaks, and the menu bar.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Mascot {
    #[default]
    Owl,
    Cat,
    Frog,
    Bunny,
    Dog,
}

impl Mascot {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Owl => "owl",
            Self::Cat => "cat",
            Self::Frog => "frog",
            Self::Bunny => "bunny",
            Self::Dog => "dog",
        }
    }

    pub fn from_str(s: &str) -> Option<Self> {
        match s.trim().to_ascii_lowercase().as_str() {
            "owl" => Some(Self::Owl),
            "cat" => Some(Self::Cat),
            "frog" => Some(Self::Frog),
            "bunny" => Some(Self::Bunny),
            "dog" => Some(Self::Dog),
            _ => None,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Owl => "Pipo",
            Self::Cat => "Momo",
            Self::Frog => "Boba",
            Self::Bunny => "Mochi",
            Self::Dog => "Miso",
        }
    }

    pub fn menu_label(self) -> &'static str {
        match self {
            Self::Owl => "Pipo the Owl (Default)",
            Self::Cat => "Momo the Cat",
            Self::Frog => "Boba the Frog",
            Self::Bunny => "Mochi the Bunny",
            Self::Dog => "Miso the Dog",
        }
    }

    /// Nominal body radius used on the floating blink overlay.
    pub fn blink_radius(self) -> f64 {
        match self {
            Self::Bunny => 34.0,
            Self::Owl | Self::Cat | Self::Frog | Self::Dog => 38.0,
        }
    }

    pub fn all() -> [Self; 5] {
        [Self::Owl, Self::Cat, Self::Frog, Self::Bunny, Self::Dog]
    }
}

/// Pose parameters driving smooth procedural animation for all avatars.
#[derive(Debug, Clone, Copy)]
pub struct MascotPose {
    /// `0.0` = eyes wide open, `1.0` = full happy blink squeeze.
    pub blink: f64,
    /// Horizontal gaze/head-turn offset in `-1.0..=1.0`.
    pub gaze_x: f64,
    /// Vertical gaze/head-turn offset in `-1.0..=1.0`.
    pub gaze_y: f64,
    /// Wing / tail / limb lift or flutter in `0.0..=1.0`.
    pub wing_lift: f64,
    /// Body breathing scale factor offset (e.g. `-0.02..=0.03`).
    pub breath: f64,
    /// Subtle ear / tuft perk or sway in `-1.0..=1.0`.
    pub ear_perk: f64,
    /// Whole-body tilt in radians.
    pub tilt: f64,
    /// Extra glow/sparkle intensity around the avatar (`0.0..=1.0`).
    pub sparkle: f64,
    /// Global alpha multiplier (`0.0..=1.0`).
    pub alpha: f64,
    /// Whether to draw the avatar's natural resting perch (branch, cushion, lilypad, meadow, mat).
    pub show_perch: bool,
    /// Whether to show the subtle corner glow/backdrop badge behind the avatar.
    pub show_soft_halo: bool,
    /// Animation phase time in seconds for sparkles/twinkles/sways.
    pub time: f64,
}

impl Default for MascotPose {
    fn default() -> Self {
        Self {
            blink: 0.0,
            gaze_x: 0.0,
            gaze_y: 0.0,
            wing_lift: 0.0,
            breath: 0.0,
            ear_perk: 0.0,
            tilt: 0.0,
            sparkle: 0.0,
            alpha: 1.0,
            show_perch: false,
            show_soft_halo: false,
            time: 0.0,
        }
    }
}

/// Harmonized color palette and copy for each avatar's Look-Away break overlay.
#[derive(Debug, Clone, Copy)]
pub struct BreakTheme {
    pub backdrop: (f64, f64, f64, f64),
    pub card_top: (f64, f64, f64, f64),
    pub card_bot: (f64, f64, f64, f64),
    pub accent_ring: (f64, f64, f64, f64),
    pub accent_dot: (f64, f64, f64, f64),
    pub pill_bg: (f64, f64, f64, f64),
    pub heading: &'static str,
}

pub fn break_theme(mascot: Mascot) -> BreakTheme {
    match mascot {
        Mascot::Owl => owl::THEME,
        Mascot::Cat => cat::THEME,
        Mascot::Frog => frog::THEME,
        Mascot::Bunny => bunny::THEME,
        Mascot::Dog => dog::THEME,
    }
}

/// Draw the selected avatar centered at `(cx, cy)` with nominal body radius `r`.
pub fn draw_mascot(mascot: Mascot, cx: f64, cy: f64, r: f64, pose: &MascotPose) {
    if pose.alpha <= 0.005 {
        return;
    }
    match mascot {
        Mascot::Owl => owl::draw(cx, cy, r, pose),
        Mascot::Cat => cat::draw(cx, cy, r, pose),
        Mascot::Frog => frog::draw(cx, cy, r, pose),
        Mascot::Bunny => bunny::draw(cx, cy, r, pose),
        Mascot::Dog => dog::draw(cx, cy, r, pose),
    }
}

/// Draw the avatar-tailored rounded-rectangle Look-Away break scene.
pub fn draw_horizon_scene(
    rect: NSRect,
    mascot: Mascot,
    time: f64,
    mascot_blink: f64,
    look_progress: f64,
) {
    let ctx = NSGraphicsContext::currentContext();
    if let Some(ref c) = ctx {
        c.saveGraphicsState();
    }

    let radius = 22.0;
    let clip = NSBezierPath::bezierPathWithRoundedRect_xRadius_yRadius(rect, radius, radius);
    clip.addClip();

    match mascot {
        Mascot::Owl => owl::draw_scene(rect, time, mascot_blink, look_progress),
        Mascot::Cat => cat::draw_scene(rect, time, mascot_blink, look_progress),
        Mascot::Frog => frog::draw_scene(rect, time, mascot_blink, look_progress),
        Mascot::Bunny => bunny::draw_scene(rect, time, mascot_blink, look_progress),
        Mascot::Dog => dog::draw_scene(rect, time, mascot_blink, look_progress),
    }

    // Subtle inner border highlight.
    srgb(1.0, 1.0, 1.0, 0.18).setStroke();
    clip.setLineWidth(1.5);
    clip.stroke();

    if let Some(ref c) = ctx {
        c.restoreGraphicsState();
    }
}

/// Create a crisp template `NSImage` silhouette matching the selected avatar for the macOS menu bar.
pub fn create_menu_bar_icon(mascot: Mascot, paused: bool) -> Retained<NSImage> {
    let size = NSSize::new(18.0, 18.0);
    let image = NSImage::initWithSize(NSImage::alloc(), size);
    #[allow(deprecated)]
    image.lockFocus();

    let ink = srgb(0.0, 0.0, 0.0, if paused { 0.48 } else { 1.0 });
    ink.setStroke();
    ink.setFill();

    match mascot {
        Mascot::Owl => owl::draw_menu_icon(paused),
        Mascot::Cat => cat::draw_menu_icon(paused),
        Mascot::Frog => frog::draw_menu_icon(paused),
        Mascot::Bunny => bunny::draw_menu_icon(paused),
        Mascot::Dog => dog::draw_menu_icon(paused),
    }

    #[allow(deprecated)]
    image.unlockFocus();
    image.setTemplate(true);
    image
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_mascots_have_valid_metadata_and_round_trip() {
        for mascot in Mascot::all() {
            assert_eq!(Mascot::from_str(mascot.as_str()), Some(mascot));
            assert!(!mascot.name().is_empty());
            assert!(!mascot.menu_label().is_empty());
            assert!(mascot.blink_radius() > 0.0);
            assert!(!break_theme(mascot).heading.is_empty());
        }
        assert_eq!(Mascot::from_str("CAT"), Some(Mascot::Cat));
        assert_eq!(Mascot::from_str("DOG"), Some(Mascot::Dog));
        assert_eq!(Mascot::from_str("unknown"), None);
    }
}
