use std::f64::consts::PI;

use objc2::rc::Retained;
use objc2::AnyThread;
use objc2_app_kit::{NSBezierPath, NSColor, NSGradient};
use objc2_foundation::{NSPoint, NSRect};

use super::primitives::{draw_oval, srgb};
use super::MascotPose;

pub(super) fn draw_sky_gradient(rect: NSRect, top: Retained<NSColor>, bot: Retained<NSColor>) {
    if let Some(grad) =
        NSGradient::initWithStartingColor_endingColor(NSGradient::alloc(), &top, &bot)
    {
        grad.drawInRect_angle(rect, -90.0);
    } else {
        top.setFill();
        NSBezierPath::fillRect(rect);
    }
}

pub(super) fn draw_sun_glow(
    cx: f64,
    cy: f64,
    glow_r: f64,
    disc_r: f64,
    glow_col: Retained<NSColor>,
    disc_col: Retained<NSColor>,
) {
    let sun_glow = draw_oval(cx, cy, glow_r, glow_r);
    if let Some(grad) = NSGradient::initWithStartingColor_endingColor(
        NSGradient::alloc(),
        &glow_col,
        &srgb(1.0, 0.88, 0.72, 0.0),
    ) {
        grad.drawInBezierPath_relativeCenterPosition(&sun_glow, NSPoint::new(0.0, 0.0));
    }
    disc_col.setFill();
    draw_oval(cx, cy, disc_r, disc_r).fill();
}

pub(super) fn draw_drifting_dots(
    x0: f64,
    y0: f64,
    w: f64,
    h: f64,
    look_progress: f64,
    color_rgb: (f64, f64, f64),
) {
    for i in 0..3 {
        let phase = (look_progress * 2.5 + i as f64 * 0.33) % 1.0;
        let dx = x0 + w * (0.37 + phase * 0.34);
        let dy = y0 + h * (0.44 + (phase * PI).sin() * 0.06);
        let alpha = (phase * PI).sin() * 0.44;
        srgb(color_rgb.0, color_rgb.1, color_rgb.2, alpha).setFill();
        draw_oval(dx, dy, 3.0, 3.0).fill();
    }
}

pub(super) fn make_scene_pose(time: f64, mascot_blink: f64) -> MascotPose {
    MascotPose {
        blink: mascot_blink,
        gaze_x: 0.72 + (time * 0.7).sin() * 0.14,
        gaze_y: 0.14,
        wing_lift: (time * 1.2).sin().abs() * 0.08,
        breath: (time * 1.9).sin() * 0.025,
        ear_perk: (time * 1.1).sin() * 0.15,
        tilt: -0.05 + (time * 0.8).sin() * 0.022,
        sparkle: if mascot_blink > 0.7 { 0.85 } else { 0.22 },
        alpha: 1.0,
        show_perch: false,
        show_soft_halo: true,
        time,
    }
}

pub(super) fn draw_cloud(cx: f64, cy: f64, scale: f64, alpha: f64) {
    srgb(1.0, 0.97, 0.93, alpha).setFill();
    draw_oval(cx, cy, 24.0 * scale, 10.5 * scale).fill();
    draw_oval(
        cx - 18.0 * scale,
        cy - 2.0 * scale,
        15.0 * scale,
        8.0 * scale,
    )
    .fill();
    draw_oval(
        cx + 18.0 * scale,
        cy - 2.5 * scale,
        16.0 * scale,
        7.5 * scale,
    )
    .fill();
    draw_oval(
        cx - 5.0 * scale,
        cy + 5.0 * scale,
        13.0 * scale,
        8.5 * scale,
    )
    .fill();
}

pub(super) fn draw_hill(
    x0: f64,
    y0: f64,
    w: f64,
    base_h: f64,
    amp: f64,
    color: Retained<NSColor>,
    phase: f64,
) {
    let hill = NSBezierPath::bezierPath();
    hill.moveToPoint(NSPoint::new(x0, y0));
    let steps = 40;
    for i in 0..=steps {
        let t = i as f64 / steps as f64;
        let x = x0 + w * t;
        let y =
            y0 + base_h + (t * PI * 2.1 + phase).sin() * amp + (t * PI * 4.0).cos() * amp * 0.25;
        hill.lineToPoint(NSPoint::new(x, y));
    }
    hill.lineToPoint(NSPoint::new(x0 + w, y0));
    hill.closePath();
    color.setFill();
    hill.fill();
}
