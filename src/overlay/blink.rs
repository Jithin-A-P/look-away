use std::cell::RefCell;

use objc2::rc::Retained;
use objc2::runtime::Bool;
use objc2::{define_class, msg_send, DefinedClass, MainThreadOnly};
use objc2_app_kit::{NSBackingStoreType, NSPanel, NSView, NSWindowStyleMask};
use objc2_foundation::{MainThreadMarker, NSPoint, NSRect, NSSize};

use crate::config::{BlinkPosition, BlinkStyle};
use crate::mascots::{draw_mascot, Mascot, MascotPose};

use super::chrome::draw_blink_badge;
use super::{active_screen_for_cursor, configure_overlay_panel};

const BLINK_WIN_W: f64 = 136.0;
const BLINK_WIN_H: f64 = 152.0;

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
            draw_mascot(d.mascot, cx, cy, d.mascot.blink_radius(), &pose);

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

    pub fn sync_perched_visibility(
        &self,
        style: BlinkStyle,
        paused: bool,
        position: BlinkPosition,
        data: BlinkViewData,
    ) {
        if style == BlinkStyle::Perched && !paused {
            self.show(position, data);
        }
    }
}
