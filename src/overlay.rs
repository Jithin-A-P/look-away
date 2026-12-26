use std::cell::RefCell;

use objc2::rc::Retained;
use objc2::runtime::{AnyObject, Bool};
use objc2::{define_class, msg_send, sel, DefinedClass, MainThreadOnly};
use objc2_app_kit::{
    NSAppearance, NSAppearanceCustomization, NSAppearanceNameDarkAqua, NSBackingStoreType,
    NSBezelStyle, NSButton, NSColor, NSEvent, NSFont, NSFontWeightMedium, NSFontWeightRegular,
    NSFontWeightSemibold, NSPanel, NSScreen, NSScreenSaverWindowLevel, NSView,
    NSWindowCollectionBehavior, NSWindowStyleMask,
};
use objc2_foundation::{MainThreadMarker, NSPoint, NSRect, NSSize, NSString};

use crate::config::{BlinkPosition, BlinkStyle, Mascot};
use crate::mascot::{
    break_theme, draw_blink_badge, draw_break_card_bg, draw_centered_text, draw_horizon_scene,
    draw_mascot, draw_progress_ring, MascotPose,
};

const BLINK_WIN_W: f64 = 136.0;
const BLINK_WIN_H: f64 = 152.0;

const CARD_W: f64 = 540.0;
const CARD_H: f64 = 456.0;

#[derive(Debug, Clone)]
pub struct BlinkViewData {
    pub mascot: Mascot,
    pub pose: MascotPose,
    pub slide_offset: f64,
    pub badge_alpha: f64,
    pub slide_dir_y: f64,
}

impl Default for BlinkViewData {
    fn default() -> Self {
        Self {
            mascot: Mascot::default(),
            pose: MascotPose::default(),
            slide_offset: 0.0,
            badge_alpha: 0.0,
            slide_dir_y: -1.0,
        }
    }
}

#[derive(Debug, Clone)]
pub struct LookAwayViewData {
    pub mascot: Mascot,
    pub progress: f64,
    pub secs_left: u64,
    pub time: f64,
    pub mascot_blink: f64,
    pub fade_alpha: f64,
    pub tip_index: usize,
    pub is_primary: bool,
}

impl Default for LookAwayViewData {
    fn default() -> Self {
        Self {
            mascot: Mascot::default(),
            progress: 0.0,
            secs_left: 20,
            time: 0.0,
            mascot_blink: 0.0,
            fade_alpha: 1.0,
            tip_index: 0,
            is_primary: true,
        }
    }
}

const TIPS: &[&str] = &[
    "Soften your gaze on something far away & take a full blink",
    "Relaxes your ciliary focusing muscles after near-screen work",
    "Ergonomics tip: position your screen 15–20° below eye level",
    "Complete blinks spread fresh lipids and calm dry eyes",
];

// === Custom NSView for the cute floating blink mascot ===
pub struct BlinkCanvasIvars {
    data: RefCell<BlinkViewData>,
}

define_class!(
    #[unsafe(super(NSView))]
    #[thread_kind = MainThreadOnly]
    #[name = "LookAwayBlinkCanvas"]
    #[ivars = BlinkCanvasIvars]
    pub struct BlinkCanvasView;

    impl BlinkCanvasView {
        #[unsafe(method(isFlipped))]
        fn is_flipped(&self) -> Bool {
            Bool::NO
        }

        #[unsafe(method(drawRect:))]
        fn draw_rect(&self, _dirty_rect: NSRect) {
            let bounds = self.bounds();
            let d = self.ivars().data.borrow();

            let cx = bounds.size.width / 2.0;
            // Slide subtly from the nearest screen edge (bottom up or top down).
            let slide_px = d.slide_offset * 22.0 * d.slide_dir_y;
            let cy = bounds.size.height * 0.56 + slide_px;

            let mut pose = d.pose;
            pose.show_soft_halo = true;
            let radius = if d.mascot == Mascot::Bunny { 34.0 } else { 38.0 };
            draw_mascot(d.mascot, cx, cy, radius, &pose);

            if d.badge_alpha > 0.02 {
                draw_blink_badge(d.mascot, cx, cy - 52.0, d.badge_alpha);
            }
        }
    }
);

impl BlinkCanvasView {
    pub fn new(mtm: MainThreadMarker, frame: NSRect) -> Retained<Self> {
        let this = Self::alloc(mtm).set_ivars(BlinkCanvasIvars {
            data: RefCell::new(BlinkViewData::default()),
        });
        unsafe { msg_send![super(this), initWithFrame: frame] }
    }

    pub fn update(&self, data: BlinkViewData) {
        *self.ivars().data.borrow_mut() = data;
        self.setNeedsDisplay(true);
    }
}

// === Custom NSView for the serene full-screen Look-Away overlay ===
pub struct LookAwayCanvasIvars {
    data: RefCell<LookAwayViewData>,
}

define_class!(
    #[unsafe(super(NSView))]
    #[thread_kind = MainThreadOnly]
    #[name = "LookAwayBreakCanvas"]
    #[ivars = LookAwayCanvasIvars]
    pub struct LookAwayCanvasView;

    impl LookAwayCanvasView {
        #[unsafe(method(isFlipped))]
        fn is_flipped(&self) -> Bool {
            Bool::NO
        }

        #[unsafe(method(drawRect:))]
        fn draw_rect(&self, _dirty_rect: NSRect) {
            let bounds = self.bounds();
            let d = self.ivars().data.borrow();
            let alpha = d.fade_alpha.clamp(0.0, 1.0);

            let theme = break_theme(d.mascot);

            // Soft avatar-themed translucent backdrop to instantly rest the eyes.
            let backdrop = NSColor::colorWithSRGBRed_green_blue_alpha(
                theme.backdrop.0,
                theme.backdrop.1,
                theme.backdrop.2,
                theme.backdrop.3,
            );
            backdrop.setFill();
            objc2_app_kit::NSBezierPath::fillRect(bounds);

            let cx = bounds.size.width / 2.0;
            let cy = bounds.size.height / 2.0;
            let card_rect = NSRect::new(
                NSPoint::new(cx - CARD_W / 2.0, cy - CARD_H / 2.0),
                NSSize::new(CARD_W, CARD_H),
            );
            draw_break_card_bg(card_rect, d.mascot);

            // Avatar-specific scenic break world with the mascot gazing into the distance.
            let scene_rect = NSRect::new(
                NSPoint::new(card_rect.origin.x + 32.0, card_rect.origin.y + CARD_H - 236.0),
                NSSize::new(CARD_W - 64.0, 204.0),
            );
            draw_horizon_scene(scene_rect, d.mascot, d.time, d.mascot_blink, d.progress);

            // Avatar-specific calming heading text.
            let title_font = NSFont::systemFontOfSize_weight(24.0, unsafe { NSFontWeightSemibold });
            let title_color = NSColor::colorWithSRGBRed_green_blue_alpha(0.99, 0.96, 0.90, 0.97);
            draw_centered_text(
                theme.heading,
                cx,
                card_rect.origin.y + 178.0,
                &title_font,
                &title_color,
            );

            // Helpful calm tip line.
            let tip = TIPS[d.tip_index % TIPS.len()];
            let sub_font = NSFont::systemFontOfSize_weight(13.0, unsafe { NSFontWeightRegular });
            let sub_color = NSColor::colorWithSRGBRed_green_blue_alpha(0.80, 0.88, 0.92, 0.86);
            draw_centered_text(tip, cx, card_rect.origin.y + 153.0, &sub_font, &sub_color);

            // Circular countdown progress ring matching the avatar theme.
            draw_progress_ring(
                d.mascot,
                cx,
                card_rect.origin.y + 98.0,
                40.0,
                d.progress,
                d.secs_left,
            );

            // Subtle rule badge on secondary monitors without buttons.
            if !d.is_primary {
                let note_font = NSFont::systemFontOfSize_weight(11.5, unsafe { NSFontWeightMedium });
                let note_color = NSColor::colorWithSRGBRed_green_blue_alpha(0.70, 0.80, 0.86, 0.65);
                let badge_text = format!("{} • 20-20-20 Rule", d.mascot.name());
                draw_centered_text(
                    &badge_text,
                    cx,
                    card_rect.origin.y + 24.0,
                    &note_font,
                    &note_color,
                );
            }
            let _ = alpha;
        }
    }
);

impl LookAwayCanvasView {
    pub fn new(mtm: MainThreadMarker, frame: NSRect) -> Retained<Self> {
        let this = Self::alloc(mtm).set_ivars(LookAwayCanvasIvars {
            data: RefCell::new(LookAwayViewData::default()),
        });
        unsafe { msg_send![super(this), initWithFrame: frame] }
    }

    pub fn update(&self, data: LookAwayViewData) {
        *self.ivars().data.borrow_mut() = data;
        self.setNeedsDisplay(true);
    }
}

/// Manages the single floating, click-through blink mascot window.
pub struct BlinkOverlay {
    panel: Retained<NSPanel>,
    canvas: Retained<BlinkCanvasView>,
    visible: RefCell<bool>,
    last_slide_dir_y: RefCell<f64>,
    mtm: MainThreadMarker,
}

impl BlinkOverlay {
    pub fn new(mtm: MainThreadMarker) -> Self {
        let frame = NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(BLINK_WIN_W, BLINK_WIN_H));
        let style = NSWindowStyleMask::Borderless | NSWindowStyleMask::NonactivatingPanel;
        let panel = NSPanel::initWithContentRect_styleMask_backing_defer(
            NSPanel::alloc(mtm),
            frame,
            style,
            NSBackingStoreType::Buffered,
            false,
        );
        configure_overlay_panel(&panel, true);

        let canvas = BlinkCanvasView::new(mtm, frame);
        panel.setContentView(Some(&canvas));

        Self {
            panel,
            canvas,
            visible: RefCell::new(false),
            last_slide_dir_y: RefCell::new(-1.0),
            mtm,
        }
    }

    pub fn position_on_active_screen(&self, position: BlinkPosition) -> f64 {
        let screen = active_screen_for_cursor(self.mtm);
        let vis = screen
            .map(|s| s.visibleFrame())
            .unwrap_or_else(|| NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(1280.0, 800.0)));
        let pad = 22.0;
        let (x, y, slide_dir_y) = match position {
            BlinkPosition::BottomRight => (
                vis.origin.x + vis.size.width - BLINK_WIN_W - pad,
                vis.origin.y + pad,
                -1.0,
            ),
            BlinkPosition::BottomLeft => (vis.origin.x + pad, vis.origin.y + pad, -1.0),
            BlinkPosition::TopRight => (
                vis.origin.x + vis.size.width - BLINK_WIN_W - pad,
                vis.origin.y + vis.size.height - BLINK_WIN_H - pad,
                1.0,
            ),
            BlinkPosition::TopLeft => (
                vis.origin.x + pad,
                vis.origin.y + vis.size.height - BLINK_WIN_H - pad,
                1.0,
            ),
            BlinkPosition::TopCenter => (
                vis.origin.x + (vis.size.width - BLINK_WIN_W) / 2.0,
                vis.origin.y + vis.size.height - BLINK_WIN_H - 12.0,
                1.0,
            ),
        };
        self.panel.setFrameOrigin(NSPoint::new(x, y));
        slide_dir_y
    }

    pub fn show(&self, position: BlinkPosition, data: BlinkViewData) {
        let mut d = data;
        let already_visible = *self.visible.borrow();
        if !already_visible {
            let dir = self.position_on_active_screen(position);
            *self.last_slide_dir_y.borrow_mut() = dir;
            d.slide_dir_y = dir;
            self.canvas.update(d);
            self.panel.orderFrontRegardless();
            *self.visible.borrow_mut() = true;
        } else {
            d.slide_dir_y = *self.last_slide_dir_y.borrow();
            self.canvas.update(d);
        }
    }

    pub fn reposition(&self, position: BlinkPosition) {
        let dir = self.position_on_active_screen(position);
        *self.last_slide_dir_y.borrow_mut() = dir;
    }

    pub fn hide(&self) {
        self.panel.orderOut(None);
        *self.visible.borrow_mut() = false;
    }

    pub fn sync_perched_visibility(&self, style: BlinkStyle, paused: bool, position: BlinkPosition) {
        if style == BlinkStyle::Perched && !paused {
            self.reposition(position);
            self.panel.orderFrontRegardless();
            *self.visible.borrow_mut() = true;
        }
    }
}

/// Manages the serene full-screen Look-Away overlay across every connected display.
pub struct LookAwayOverlay {
    windows: RefCell<Vec<(Retained<NSPanel>, Retained<LookAwayCanvasView>)>>,
    mtm: MainThreadMarker,
}

impl LookAwayOverlay {
    pub fn new(mtm: MainThreadMarker) -> Self {
        Self {
            windows: RefCell::new(Vec::new()),
            mtm,
        }
    }

    pub fn show(&self, target: &AnyObject, data: LookAwayViewData) {
        self.hide();

        let screens = NSScreen::screens(self.mtm);
        let main_frame = NSScreen::mainScreen(self.mtm).map(|s| s.frame());
        let mut created = Vec::new();

        for i in 0..screens.count() {
            let screen = screens.objectAtIndex(i);
            let frame = screen.frame();
            let is_primary = match main_frame {
                Some(mf) => {
                    (mf.origin.x - frame.origin.x).abs() < 1.0
                        && (mf.origin.y - frame.origin.y).abs() < 1.0
                }
                None => i == 0,
            };

            let style = NSWindowStyleMask::Borderless | NSWindowStyleMask::NonactivatingPanel;
            let panel = NSPanel::initWithContentRect_styleMask_backing_defer(
                NSPanel::alloc(self.mtm),
                frame,
                style,
                NSBackingStoreType::Buffered,
                false,
            );
            configure_overlay_panel(&panel, false);

            let local_bounds = NSRect::new(NSPoint::new(0.0, 0.0), frame.size);
            let canvas = LookAwayCanvasView::new(mtm_or_self(&self.mtm), local_bounds);
            if let Some(dark) = NSAppearance::appearanceNamed(unsafe { NSAppearanceNameDarkAqua }) {
                canvas.setAppearance(Some(&dark));
            }

            let mut view_data = data.clone();
            view_data.is_primary = is_primary;
            canvas.update(view_data);

            if is_primary {
                // Attach crisp interactive buttons centered at bottom of card.
                let cx = frame.size.width / 2.0;
                let card_bottom = frame.size.height / 2.0 - CARD_H / 2.0;
                let btn_y = card_bottom + 18.0;

                let skip_btn = make_card_button(
                    self.mtm,
                    "Skip Break",
                    NSRect::new(NSPoint::new(cx - 122.0, btn_y), NSSize::new(112.0, 30.0)),
                    target,
                    sel!(skipBreak:),
                );
                let snooze_btn = make_card_button(
                    self.mtm,
                    "Snooze 5 min",
                    NSRect::new(NSPoint::new(cx + 10.0, btn_y), NSSize::new(112.0, 30.0)),
                    target,
                    sel!(snoozeBreak:),
                );
                canvas.addSubview(&skip_btn);
                canvas.addSubview(&snooze_btn);
            }

            panel.setAlphaValue(data.fade_alpha.clamp(0.0, 1.0));
            panel.setContentView(Some(&canvas));
            panel.orderFrontRegardless();
            created.push((panel, canvas));
        }

        *self.windows.borrow_mut() = created;
    }

    pub fn update(&self, data: &LookAwayViewData) {
        let windows = self.windows.borrow();
        let alpha = data.fade_alpha.clamp(0.0, 1.0);
        for (panel, canvas) in windows.iter() {
            let mut d = data.clone();
            d.is_primary = canvas.ivars().data.borrow().is_primary;
            panel.setAlphaValue(alpha);
            canvas.update(d);
        }
    }

    pub fn hide(&self) {
        let old: Vec<_> = self.windows.borrow_mut().drain(..).collect();
        for (panel, _) in old {
            panel.orderOut(None);
        }
    }
}

fn mtm_or_self(mtm: &MainThreadMarker) -> MainThreadMarker {
    *mtm
}

fn configure_overlay_panel(panel: &NSPanel, click_through: bool) {
    panel.setOpaque(false);
    panel.setBackgroundColor(Some(&NSColor::clearColor()));
    panel.setHasShadow(false);
    panel.setLevel(NSScreenSaverWindowLevel);
    panel.setIgnoresMouseEvents(click_through);
    panel.setFloatingPanel(true);
    panel.setHidesOnDeactivate(false);
    panel.setBecomesKeyOnlyIfNeeded(true);
    panel.setCollectionBehavior(
        NSWindowCollectionBehavior::CanJoinAllSpaces
            | NSWindowCollectionBehavior::FullScreenAuxiliary
            | NSWindowCollectionBehavior::Stationary
            | NSWindowCollectionBehavior::IgnoresCycle,
    );
}

fn make_card_button(
    mtm: MainThreadMarker,
    title: &str,
    frame: NSRect,
    target: &AnyObject,
    action: objc2::runtime::Sel,
) -> Retained<NSButton> {
    let title_ns = NSString::from_str(title);
    let btn = unsafe { NSButton::buttonWithTitle_target_action(&title_ns, Some(target), Some(action), mtm) };
    btn.setFrame(frame);
    btn.setBezelStyle(NSBezelStyle::Push);
    btn.setFont(Some(&NSFont::systemFontOfSize_weight(12.5, unsafe {
        NSFontWeightMedium
    })));
    btn
}

fn active_screen_for_cursor(mtm: MainThreadMarker) -> Option<Retained<NSScreen>> {
    let mouse = NSEvent::mouseLocation();
    let screens = NSScreen::screens(mtm);
    for i in 0..screens.count() {
        let s = screens.objectAtIndex(i);
        let f = s.frame();
        if mouse.x >= f.origin.x
            && mouse.x <= f.origin.x + f.size.width
            && mouse.y >= f.origin.y
            && mouse.y <= f.origin.y + f.size.height
        {
            return Some(s);
        }
    }
    NSScreen::mainScreen(mtm)
}
