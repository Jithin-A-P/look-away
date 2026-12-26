use std::f64::consts::PI;

use objc2::rc::Retained;
use objc2::AnyThread;
use objc2_app_kit::{NSBezierPath, NSColor, NSGradient, NSLineCapStyle};
use objc2_foundation::{NSPoint, NSRect};

use super::primitives::{
    draw_mascot_eye, draw_menu_bar_eyes, draw_oval, draw_soft_halo, draw_sparkles_if_active, srgb,
    with_ctx_transform, EyeStyle,
};
use super::scene_helpers::{
    draw_cloud, draw_hill, draw_sky_gradient, draw_sun_glow, make_scene_pose,
};
use super::{BreakTheme, MascotPose};

pub(super) const THEME: BreakTheme = BreakTheme {
    backdrop: (0.10, 0.08, 0.13, 0.73),
    card_top: (0.17, 0.14, 0.21, 0.90),
    card_bot: (0.12, 0.10, 0.16, 0.94),
    accent_ring: (0.97, 0.72, 0.77, 0.96),
    accent_dot: (1.0, 0.88, 0.90, 0.95),
    pill_bg: (0.21, 0.16, 0.23, 0.86),
    heading: "Soften Your Focus",
};

/// Draw Mochi the Bunny — soft cream-oat bunny with tall blush-lined ears and cotton tail.
pub(super) fn draw(cx: f64, cy: f64, r: f64, pose: &MascotPose) {
    let a = pose.alpha.clamp(0.0, 1.0);
    let gaze_x = pose.gaze_x.clamp(-1.0, 1.0);
    let gaze_y = pose.gaze_y.clamp(-1.0, 1.0);
    let blink = pose.blink.clamp(0.0, 1.0);

    if pose.show_soft_halo {
        draw_soft_halo(cx, cy, r, (0.88, 0.72, 0.76), a);
    }

    let body_sx = 1.0 - pose.breath * 0.30;
    let body_sy = 1.0 + pose.breath * 0.85;

    with_ctx_transform(cx, cy, pose.tilt, r * body_sx, r * body_sy, || {
        if pose.show_perch {
            draw_meadow_mound(a);
        } else {
            let shadow = draw_oval(0.0, -1.03, 0.66, 0.11);
            srgb(0.20, 0.15, 0.16, 0.17 * a).setFill();
            shadow.fill();
        }

        // === Fluffy cotton puff tail peeking at the side ===
        let tail_bob = pose.wing_lift * 0.08 + (pose.time * 2.4).sin() * 0.02;
        let tail = draw_oval(-0.80, -0.58 + tail_bob, 0.22, 0.20);
        srgb(1.0, 0.99, 0.98, a).setFill();
        tail.fill();
        srgb(0.50, 0.42, 0.39, 0.40 * a).setStroke();
        tail.setLineWidth(0.026);
        tail.stroke();

        // === Tall soft blush-lined bunny ears ===
        let ear_sway = pose.ear_perk * 0.11 + (pose.time * 1.4).sin() * 0.03;
        for &(side, base_angle, extra_sway) in &[(-1.0_f64, 0.14, 0.45), (1.0_f64, -0.20, 1.0)] {
            with_ctx_transform(
                side * 0.30,
                0.62,
                base_angle + side * ear_sway * extra_sway,
                1.0,
                1.0,
                || {
                    let outer = draw_oval(0.0, 0.44, 0.22, 0.50);
                    let ear_top = srgb(1.0, 0.98, 0.95, a);
                    let ear_bot = srgb(0.91, 0.86, 0.82, a);
                    if let Some(grad) = NSGradient::initWithStartingColor_endingColor(
                        NSGradient::alloc(),
                        &ear_top,
                        &ear_bot,
                    ) {
                        grad.drawInBezierPath_angle(&outer, -90.0);
                    } else {
                        ear_top.setFill();
                        outer.fill();
                    }

                    // Dusty-rose pink inner ear oval.
                    let inner = draw_oval(0.0, 0.42, 0.115, 0.36);
                    srgb(0.96, 0.75, 0.77, 0.92 * a).setFill();
                    inner.fill();

                    srgb(0.48, 0.40, 0.37, 0.48 * a).setStroke();
                    outer.setLineWidth(0.030);
                    outer.stroke();
                },
            );
        }

        // === Squishy mochi bunny body ===
        let body = NSBezierPath::bezierPath();
        body.moveToPoint(NSPoint::new(0.0, 0.84));
        body.curveToPoint_controlPoint1_controlPoint2(
            NSPoint::new(0.86, 0.20),
            NSPoint::new(0.56, 0.84),
            NSPoint::new(0.86, 0.60),
        );
        body.curveToPoint_controlPoint1_controlPoint2(
            NSPoint::new(0.76, -0.68),
            NSPoint::new(0.95, -0.22),
            NSPoint::new(0.90, -0.52),
        );
        body.curveToPoint_controlPoint1_controlPoint2(
            NSPoint::new(0.0, -0.94),
            NSPoint::new(0.56, -0.92),
            NSPoint::new(0.28, -0.94),
        );
        body.curveToPoint_controlPoint1_controlPoint2(
            NSPoint::new(-0.76, -0.68),
            NSPoint::new(-0.28, -0.94),
            NSPoint::new(-0.56, -0.92),
        );
        body.curveToPoint_controlPoint1_controlPoint2(
            NSPoint::new(-0.86, 0.20),
            NSPoint::new(-0.90, -0.52),
            NSPoint::new(-0.95, -0.22),
        );
        body.curveToPoint_controlPoint1_controlPoint2(
            NSPoint::new(0.0, 0.84),
            NSPoint::new(-0.86, 0.60),
            NSPoint::new(-0.56, 0.84),
        );
        body.closePath();

        let top_col = srgb(1.0, 0.98, 0.95, a);
        let bot_col = srgb(0.91, 0.85, 0.80, a);
        if let Some(grad) =
            NSGradient::initWithStartingColor_endingColor(NSGradient::alloc(), &top_col, &bot_col)
        {
            grad.drawInBezierPath_angle(&body, -90.0);
        } else {
            top_col.setFill();
            body.fill();
        }

        // Soft warm belly patch.
        let belly = draw_oval(gaze_x * 0.04, -0.42, 0.54, 0.44);
        srgb(1.0, 0.995, 0.985, 0.90 * a).setFill();
        belly.fill();

        // Subtle crown fur tuft.
        srgb(1.0, 0.99, 0.97, a).setFill();
        draw_oval(-0.04, 0.82, 0.14, 0.08).fill();
        draw_oval(0.06, 0.80, 0.11, 0.07).fill();

        srgb(0.48, 0.40, 0.37, 0.48 * a).setStroke();
        body.setLineWidth(0.032);
        body.stroke();

        let face_shift_x = gaze_x * 0.10;
        let face_shift_y = gaze_y * 0.04;

        // === Petal-pink blush cheeks ===
        let blush_alpha = (0.44 + blink * 0.22) * a;
        srgb(0.97, 0.62, 0.68, blush_alpha).setFill();
        draw_oval(-0.46 + face_shift_x, 0.05 + face_shift_y, 0.135, 0.072).fill();
        draw_oval(0.46 + face_shift_x, 0.05 + face_shift_y, 0.135, 0.072).fill();

        // === Big glossy cocoa-espresso bunny eyes ===
        let eye_style = EyeStyle {
            socket_color: srgb(0.92, 0.86, 0.83, 0.45 * a),
            lid_color: srgb(0.98, 0.95, 0.92, a),
            iris_top: srgb(0.20, 0.14, 0.12, a),
            iris_bot: srgb(0.38, 0.26, 0.22, a),
            ink_color: srgb(0.26, 0.19, 0.17, a),
        };
        draw_mascot_eye(
            -0.31 + face_shift_x,
            0.25 + face_shift_y,
            0.195,
            gaze_x,
            gaze_y,
            blink,
            -1.0,
            a,
            &eye_style,
        );
        draw_mascot_eye(
            0.31 + face_shift_x,
            0.25 + face_shift_y,
            0.195,
            gaze_x,
            gaze_y,
            blink,
            1.0,
            a,
            &eye_style,
        );

        // === Tiny pink rounded nose & soft 'w' bunny mouth ===
        let nx = face_shift_x * 1.1;
        let ny = 0.11 + face_shift_y;
        srgb(0.95, 0.58, 0.64, a).setFill();
        draw_oval(nx, ny, 0.058, 0.040).fill();

        srgb(0.38, 0.28, 0.25, 0.86 * a).setStroke();
        for side in [-1.0_f64, 1.0_f64] {
            let mouth = NSBezierPath::bezierPath();
            mouth.moveToPoint(NSPoint::new(nx, ny - 0.032));
            mouth.curveToPoint_controlPoint1_controlPoint2(
                NSPoint::new(nx + side * 0.115, ny - 0.058),
                NSPoint::new(nx + side * 0.015, ny - 0.105),
                NSPoint::new(nx + side * 0.092, ny - 0.095),
            );
            mouth.setLineWidth(0.030);
            mouth.setLineCapStyle(NSLineCapStyle::Round);
            mouth.stroke();
        }

        // === Cute tucked paws ===
        for side in [-1.0_f64, 1.0_f64] {
            let px = side * 0.29;
            let py = -0.89 + pose.wing_lift * 0.04;
            let paw = draw_oval(px, py, 0.185, 0.115);
            srgb(1.0, 0.99, 0.97, a).setFill();
            paw.fill();
            srgb(0.48, 0.40, 0.37, 0.45 * a).setStroke();
            paw.setLineWidth(0.026);
            paw.stroke();
            for tx in [-0.055, 0.055] {
                let toe = NSBezierPath::bezierPath();
                toe.moveToPoint(NSPoint::new(px + tx, py - 0.092));
                toe.lineToPoint(NSPoint::new(px + tx, py - 0.028));
                toe.setLineWidth(0.020);
                toe.setLineCapStyle(NSLineCapStyle::Round);
                toe.stroke();
            }
        }

        draw_sparkles_if_active(pose, a);
    });
}

/// Soft mossy meadow mound with tiny daisies for Mochi the Bunny.
fn draw_meadow_mound(a: f64) {
    srgb(0.16, 0.24, 0.16, 0.20 * a).setFill();
    draw_oval(0.0, -1.09, 1.06, 0.12).fill();

    let mound = draw_oval(0.0, -0.96, 1.04, 0.22);
    let top_col = srgb(0.56, 0.78, 0.52, a);
    let bot_col = srgb(0.36, 0.58, 0.37, a);
    if let Some(grad) =
        NSGradient::initWithStartingColor_endingColor(NSGradient::alloc(), &top_col, &bot_col)
    {
        grad.drawInBezierPath_angle(&mound, -90.0);
    } else {
        top_col.setFill();
        mound.fill();
    }

    // Soft grass blades peeking up around the sides.
    srgb(0.45, 0.69, 0.44, a).setStroke();
    for &(gx, gy, dx, dy) in &[
        (-0.84, -0.92, -0.10, 0.20),
        (-0.76, -0.90, 0.06, 0.18),
        (0.80, -0.91, 0.10, 0.20),
        (0.72, -0.89, -0.05, 0.17),
    ] {
        let blade = NSBezierPath::bezierPath();
        blade.moveToPoint(NSPoint::new(gx, gy));
        blade.curveToPoint_controlPoint1_controlPoint2(
            NSPoint::new(gx + dx, gy + dy),
            NSPoint::new(gx + dx * 0.2, gy + dy * 0.6),
            NSPoint::new(gx + dx * 0.8, gy + dy * 0.85),
        );
        blade.setLineWidth(0.036);
        blade.setLineCapStyle(NSLineCapStyle::Round);
        blade.stroke();
    }

    // Tiny daisy blossoms.
    draw_mini_daisy(-0.74, -0.84, 0.11, srgb(1.0, 0.98, 0.95, a), a);
    draw_mini_daisy(0.78, -0.85, 0.095, srgb(1.0, 0.86, 0.90, a), a);

    srgb(0.24, 0.40, 0.24, 0.42 * a).setStroke();
    mound.setLineWidth(0.026);
    mound.stroke();
}

fn draw_mini_daisy(cx: f64, cy: f64, r: f64, petal_col: Retained<NSColor>, a: f64) {
    petal_col.setFill();
    for i in 0..5 {
        let ang = (i as f64 / 5.0) * std::f64::consts::TAU;
        let px = cx + ang.cos() * r * 0.56;
        let py = cy + ang.sin() * r * 0.56;
        draw_oval(px, py, r * 0.36, r * 0.36).fill();
    }
    srgb(0.98, 0.82, 0.38, a).setFill();
    draw_oval(cx, cy, r * 0.30, r * 0.30).fill();
}

/// Mochi the Bunny — pastel spring meadow hills dotted with daisies & drifting dandelion puffs.
pub(super) fn draw_scene(rect: NSRect, time: f64, mascot_blink: f64, look_progress: f64) {
    let (x0, y0, w, h) = (
        rect.origin.x,
        rect.origin.y,
        rect.size.width,
        rect.size.height,
    );
    draw_sky_gradient(
        rect,
        srgb(0.45, 0.58, 0.78, 1.0),
        srgb(0.99, 0.87, 0.86, 1.0),
    );

    draw_sun_glow(
        x0 + w * 0.78,
        y0 + h * 0.62 + (time * 0.35).sin() * 2.0,
        90.0,
        25.0,
        srgb(1.0, 0.95, 0.82, 0.64),
        srgb(1.0, 0.98, 0.90, 0.96),
    );

    let drift1 = ((time * 8.5) % (w + 150.0)) - 75.0;
    let drift2 = (((time * 5.2) + w * 0.55) % (w + 160.0)) - 80.0;
    draw_cloud(x0 + drift1, y0 + h * 0.76, 1.02, 0.62);
    draw_cloud(x0 + drift2, y0 + h * 0.64, 0.74, 0.48);

    // Rolling pastel meadow hills.
    draw_hill(
        x0,
        y0,
        w,
        h * 0.42,
        h * 0.12,
        srgb(0.62, 0.79, 0.62, 0.90),
        0.7,
    );
    draw_hill(
        x0,
        y0,
        w,
        h * 0.30,
        h * 0.10,
        srgb(0.48, 0.69, 0.49, 0.95),
        2.1,
    );
    draw_hill(
        x0,
        y0,
        w,
        h * 0.18,
        h * 0.06,
        srgb(0.36, 0.58, 0.39, 1.0),
        3.4,
    );

    // Scattered meadow daisies.
    for &(dx, dy, dr, blush) in &[
        (0.46, 0.22, 6.0, false),
        (0.56, 0.14, 5.2, true),
        (0.66, 0.24, 5.6, false),
        (0.75, 0.16, 6.5, true),
        (0.86, 0.21, 5.0, false),
        (0.92, 0.12, 5.8, true),
        (0.11, 0.13, 5.5, false),
    ] {
        let pcol = if blush {
            srgb(1.0, 0.84, 0.88, 0.96)
        } else {
            srgb(1.0, 0.99, 0.96, 0.96)
        };
        draw_mini_daisy(x0 + w * dx, y0 + h * dy, dr, pcol, 1.0);
    }

    // Soft floating dandelion puffs drifting on the morning breeze.
    for i in 0..4 {
        let phase = (look_progress * 1.9 + i as f64 * 0.25) % 1.0;
        let px = x0 + w * (0.34 + phase * 0.48);
        let py = y0 + h * (0.36 + (phase * PI * 1.6 + i as f64).sin() * 0.10 + phase * 0.12);
        let alpha = (phase * PI).sin() * 0.72;
        srgb(1.0, 0.99, 0.97, alpha).setFill();
        draw_oval(px, py, 3.2, 3.2).fill();
        srgb(1.0, 0.99, 0.97, alpha * 0.6).setStroke();
        let tail = NSBezierPath::bezierPath();
        tail.moveToPoint(NSPoint::new(px - 2.0, py));
        tail.lineToPoint(NSPoint::new(px - 7.5, py - 2.5));
        tail.setLineWidth(1.0);
        tail.stroke();
    }

    let mut pose = make_scene_pose(time, mascot_blink);
    pose.show_perch = true;
    draw(x0 + w * 0.25, y0 + h * 0.41, 41.0, &pose);
}

pub(super) fn draw_menu_icon(paused: bool) {
    // Tall upright bunny ears.
    for cx in [6.4_f64, 11.6_f64] {
        let ear = draw_oval(cx, 13.0, 1.85, 3.6);
        ear.setLineWidth(1.45);
        ear.stroke();
    }

    // Round mochi head overlapping lower ear line slightly.
    let face = draw_oval(9.0, 6.4, 5.8, 4.4);
    face.setLineWidth(1.5);
    face.stroke();

    draw_menu_bar_eyes(6.7, 11.3, 6.9, 1.2, paused);

    // Tiny cute nose dot.
    draw_oval(9.0, 4.9, 0.85, 0.6).fill();
}
