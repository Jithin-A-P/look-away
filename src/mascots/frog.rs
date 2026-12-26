use objc2::AnyThread;
use objc2_app_kit::{NSBezierPath, NSGradient, NSLineCapStyle, NSLineJoinStyle};
use objc2_foundation::{NSPoint, NSRect, NSSize};

use super::primitives::{
    draw_mascot_eye, draw_menu_bar_eyes, draw_oval, draw_soft_halo, draw_sparkles_if_active, srgb,
    with_ctx_transform, EyeStyle,
};
use super::scene_helpers::{
    draw_cloud, draw_drifting_dots, draw_hill, draw_sky_gradient, draw_sun_glow, make_scene_pose,
};
use super::{BreakTheme, MascotPose};

pub(super) const THEME: BreakTheme = BreakTheme {
    backdrop: (0.04, 0.11, 0.10, 0.74),
    card_top: (0.08, 0.18, 0.16, 0.90),
    card_bot: (0.06, 0.13, 0.12, 0.94),
    accent_ring: (0.60, 0.86, 0.62, 0.96),
    accent_dot: (0.82, 0.96, 0.80, 0.95),
    pill_bg: (0.11, 0.22, 0.18, 0.86),
    heading: "Rest Your Eyes",
};

/// Draw Boba the Frog — plump matcha-sage frog with raised expressive eyes and lilypad perch.
pub(super) fn draw(cx: f64, cy: f64, r: f64, pose: &MascotPose) {
    let a = pose.alpha.clamp(0.0, 1.0);
    let gaze_x = pose.gaze_x.clamp(-1.0, 1.0);
    let gaze_y = pose.gaze_y.clamp(-1.0, 1.0);
    let blink = pose.blink.clamp(0.0, 1.0);

    if pose.show_soft_halo {
        draw_soft_halo(cx, cy, r, (0.42, 0.72, 0.44), a);
    }

    let body_sx = 1.0 + pose.breath * 0.45;
    let body_sy = 1.0 - pose.breath * 0.35 + pose.breath * 0.95;

    with_ctx_transform(cx, cy, pose.tilt, r * body_sx, r * body_sy, || {
        if pose.show_perch {
            draw_lilypad_perch(a, pose.time);
        } else {
            let shadow = draw_oval(0.0, -0.98, 0.74, 0.11);
            srgb(0.09, 0.19, 0.11, 0.18 * a).setFill();
            shadow.fill();
        }

        let face_shift_x = gaze_x * 0.08;
        let face_shift_y = gaze_y * 0.03;

        // === Raised eye domes (drawn behind the body outline first for seamless silhouette) ===
        let dome_top = srgb(0.58, 0.81, 0.52, a);
        let dome_bot = srgb(0.45, 0.70, 0.41, a);
        for side in [-1.0_f64, 1.0_f64] {
            let dx = side * 0.42 + face_shift_x * 0.5;
            let dy = 0.50 + pose.ear_perk * 0.035;
            let dome = draw_oval(dx, dy, 0.325, 0.325);
            if let Some(grad) = NSGradient::initWithStartingColor_endingColor(
                NSGradient::alloc(),
                &dome_top,
                &dome_bot,
            ) {
                grad.drawInBezierPath_angle(&dome, -90.0);
            } else {
                dome_top.setFill();
                dome.fill();
            }
            srgb(0.19, 0.36, 0.21, 0.52 * a).setStroke();
            dome.setLineWidth(0.032);
            dome.stroke();
        }

        // === Plump squat frog body ===
        let body = draw_oval(0.0, -0.14, 0.88, 0.72);
        let top_col = srgb(0.56, 0.79, 0.50, a);
        let bot_col = srgb(0.37, 0.62, 0.37, a);
        if let Some(grad) =
            NSGradient::initWithStartingColor_endingColor(NSGradient::alloc(), &top_col, &bot_col)
        {
            grad.drawInBezierPath_angle(&body, -90.0);
        } else {
            top_col.setFill();
            body.fill();
        }

        // Soft outline on main body (drawn before eye dome inner fill to blend nicely).
        srgb(0.19, 0.36, 0.21, 0.52 * a).setStroke();
        body.setLineWidth(0.032);
        body.stroke();

        // Blend inner base of eye domes seamlessly over the top stroke.
        for side in [-1.0_f64, 1.0_f64] {
            let dx = side * 0.42 + face_shift_x * 0.5;
            let dy = 0.44 + pose.ear_perk * 0.035;
            dome_top.setFill();
            draw_oval(dx, dy, 0.29, 0.24).fill();
        }

        // Soft highlight sheen on forehead.
        srgb(0.82, 0.94, 0.76, 0.28 * a).setFill();
        draw_oval(0.0, 0.36, 0.28, 0.10).fill();

        // === Warm cream belly patch ===
        let belly = draw_oval(gaze_x * 0.04, -0.44, 0.60, 0.38);
        let belly_top = srgb(0.99, 0.98, 0.89, a);
        let belly_bot = srgb(0.94, 0.91, 0.76, a);
        if let Some(grad) = NSGradient::initWithStartingColor_endingColor(
            NSGradient::alloc(),
            &belly_top,
            &belly_bot,
        ) {
            grad.drawInBezierPath_angle(&belly, -90.0);
        } else {
            belly_top.setFill();
            belly.fill();
        }

        // === Big glossy raised frog eyes ===
        let eye_style = EyeStyle {
            socket_color: srgb(0.76, 0.90, 0.70, 0.28 * a),
            lid_color: srgb(0.56, 0.79, 0.50, a),
            iris_top: srgb(0.12, 0.18, 0.14, a),
            iris_bot: srgb(0.22, 0.38, 0.24, a),
            ink_color: srgb(0.14, 0.26, 0.16, a),
        };
        for side in [-1.0_f64, 1.0_f64] {
            let ex = side * 0.42 + face_shift_x * 0.5;
            let ey = 0.50 + pose.ear_perk * 0.035 + face_shift_y;
            draw_mascot_eye(ex, ey, 0.22, gaze_x, gaze_y, blink, side, a, &eye_style);
        }

        // === Cute coral-peach blush cheeks ===
        let blush_alpha = (0.44 + blink * 0.22) * a;
        srgb(0.98, 0.59, 0.56, blush_alpha).setFill();
        draw_oval(-0.52 + face_shift_x, 0.04 + face_shift_y, 0.14, 0.078).fill();
        draw_oval(0.52 + face_shift_x, 0.04 + face_shift_y, 0.14, 0.078).fill();

        // === Tiny nostril dots ===
        srgb(0.20, 0.36, 0.22, 0.72 * a).setFill();
        draw_oval(-0.08 + face_shift_x, 0.18 + face_shift_y, 0.028, 0.022).fill();
        draw_oval(0.08 + face_shift_x, 0.18 + face_shift_y, 0.028, 0.022).fill();

        // === Wide happy frog smile ===
        let smile = NSBezierPath::bezierPath();
        let sx = face_shift_x * 0.9;
        let sy = 0.05 + face_shift_y;
        smile.moveToPoint(NSPoint::new(sx - 0.32, sy + 0.03));
        smile.curveToPoint_controlPoint1_controlPoint2(
            NSPoint::new(sx + 0.32, sy + 0.03),
            NSPoint::new(sx - 0.14, sy - 0.12 - blink * 0.05),
            NSPoint::new(sx + 0.14, sy - 0.12 - blink * 0.05),
        );
        smile.setLineWidth(0.038);
        smile.setLineCapStyle(NSLineCapStyle::Round);
        srgb(0.16, 0.30, 0.18, 0.90 * a).setStroke();
        smile.stroke();

        // === Cute webbed frog feet ===
        for side in [-1.0_f64, 1.0_f64] {
            let fx = side * 0.44;
            let fy = -0.84 + pose.wing_lift * 0.05;
            srgb(0.45, 0.70, 0.40, a).setFill();
            srgb(0.19, 0.36, 0.21, 0.48 * a).setStroke();
            for &(ox, oy, rx, ry) in &[
                (-side * 0.08, -0.02, 0.085, 0.068),
                (side * 0.02, -0.03, 0.085, 0.072),
                (side * 0.12, -0.01, 0.080, 0.064),
            ] {
                let toe = draw_oval(fx + ox, fy + oy, rx, ry);
                toe.fill();
                toe.setLineWidth(0.022);
                toe.stroke();
            }
        }

        draw_sparkles_if_active(pose, a);
    });
}

/// Floating notched lilypad with gentle water ripples for Boba the Frog.
fn draw_lilypad_perch(a: f64, time: f64) {
    // Subtle animated concentric pond ripples.
    let r1 = 1.06 + (time * 1.4).sin() * 0.05;
    let ripple = draw_oval(0.0, -0.98, r1, 0.21);
    srgb(0.76, 0.95, 0.90, (0.34 - (time * 1.4).sin() * 0.08) * a).setStroke();
    ripple.setLineWidth(0.025);
    ripple.stroke();

    let r2 = 1.24 + (time * 1.4 + 1.2).sin() * 0.05;
    let ripple2 = draw_oval(0.0, -0.98, r2, 0.25);
    srgb(0.76, 0.95, 0.90, 0.18 * a).setStroke();
    ripple2.setLineWidth(0.018);
    ripple2.stroke();

    // Main floating lilypad ellipse with subtle depth edge.
    srgb(0.18, 0.39, 0.26, 0.85 * a).setFill();
    draw_oval(0.0, -0.99, 1.00, 0.19).fill();

    let pad = draw_oval(0.0, -0.94, 0.98, 0.18);
    let top_col = srgb(0.42, 0.72, 0.45, a);
    let bot_col = srgb(0.26, 0.54, 0.33, a);
    if let Some(grad) =
        NSGradient::initWithStartingColor_endingColor(NSGradient::alloc(), &top_col, &bot_col)
    {
        grad.drawInBezierPath_angle(&pad, -90.0);
    } else {
        top_col.setFill();
        pad.fill();
    }

    // Little V-notch on the right edge of the lilypad.
    let notch = NSBezierPath::bezierPath();
    notch.moveToPoint(NSPoint::new(0.55, -0.95));
    notch.lineToPoint(NSPoint::new(1.02, -0.89));
    notch.lineToPoint(NSPoint::new(0.98, -1.03));
    notch.closePath();
    srgb(0.18, 0.39, 0.36, 0.80 * a).setFill();
    notch.fill();

    srgb(0.14, 0.31, 0.19, 0.50 * a).setStroke();
    pad.setLineWidth(0.026);
    pad.stroke();

    // Tiny pink lotus bud resting beside Boba.
    draw_mini_lotus(-0.78, -0.85, 0.20, a);
}

fn draw_mini_lotus(cx: f64, cy: f64, size: f64, a: f64) {
    for (ox, angle, col) in [
        (-size * 0.42, 0.35, srgb(0.96, 0.70, 0.78, 0.94 * a)),
        (size * 0.42, -0.35, srgb(0.96, 0.70, 0.78, 0.94 * a)),
        (0.0, 0.0, srgb(0.99, 0.82, 0.86, a)),
    ] {
        with_ctx_transform(cx + ox, cy, angle, 1.0, 1.0, || {
            let petal = draw_oval(0.0, size * 0.24, size * 0.34, size * 0.54);
            col.setFill();
            petal.fill();
        });
    }
    srgb(0.98, 0.86, 0.45, 0.92 * a).setFill();
    draw_oval(cx, cy + size * 0.08, size * 0.18, size * 0.12).fill();
}

/// Boba the Frog — tranquil misty dawn lotus pond with shimmering ripples & blooming lotus.
pub(super) fn draw_scene(rect: NSRect, time: f64, mascot_blink: f64, look_progress: f64) {
    let (x0, y0, w, h) = (
        rect.origin.x,
        rect.origin.y,
        rect.size.width,
        rect.size.height,
    );
    draw_sky_gradient(
        rect,
        srgb(0.18, 0.40, 0.42, 1.0),
        srgb(0.95, 0.87, 0.78, 1.0),
    );

    let sun_cx = x0 + w * 0.74;
    let sun_cy = y0 + h * 0.56 + (time * 0.35).sin() * 2.5;
    draw_sun_glow(
        sun_cx,
        sun_cy,
        92.0,
        26.0,
        srgb(1.0, 0.94, 0.80, 0.58),
        srgb(1.0, 0.97, 0.88, 0.94),
    );

    let drift = ((time * 6.5) % (w + 150.0)) - 75.0;
    draw_cloud(x0 + drift, y0 + h * 0.75, 0.88, 0.38);

    // Distant misty shoreline & gentle hills.
    let water_h = h * 0.43;
    draw_hill(
        x0,
        y0 + water_h - 4.0,
        w,
        h * 0.14,
        h * 0.06,
        srgb(0.24, 0.42, 0.39, 0.78),
        1.1,
    );
    draw_hill(
        x0,
        y0 + water_h - 4.0,
        w,
        h * 0.07,
        h * 0.03,
        srgb(0.17, 0.32, 0.29, 0.92),
        2.6,
    );

    // Calm shimmering pond water.
    let water_rect = NSRect::new(NSPoint::new(x0, y0), NSSize::new(w, water_h));
    draw_sky_gradient(
        water_rect,
        srgb(0.18, 0.40, 0.40, 1.0),
        srgb(0.08, 0.22, 0.23, 1.0),
    );

    // Soft sun reflection shimmer stripes on water surface.
    for i in 0..6 {
        let frac = i as f64 / 5.0;
        let ry = y0 + water_h * (0.86 - frac * 0.70);
        let rw = 34.0 * (1.0 - frac * 0.45) + (time * 1.8 + i as f64).sin() * 5.0;
        srgb(1.0, 0.92, 0.76, 0.34 * (1.0 - frac * 0.65)).setFill();
        draw_oval(sun_cx, ry, rw, 2.2).fill();
    }

    // Gentle distant reeds / cattails along left & right pond edges.
    for &(rx, rh, lean) in &[
        (0.06, 86.0, 0.08),
        (0.09, 68.0, -0.05),
        (0.91, 78.0, -0.09),
        (0.95, 60.0, 0.06),
    ] {
        let base_x = x0 + w * rx;
        let sway = (time * 1.4 + rx * 10.0).sin() * 3.0;
        let stalk = NSBezierPath::bezierPath();
        stalk.moveToPoint(NSPoint::new(base_x, y0 + water_h - 8.0));
        stalk.curveToPoint_controlPoint1_controlPoint2(
            NSPoint::new(base_x + lean * 36.0 + sway, y0 + water_h + rh - 10.0),
            NSPoint::new(base_x + lean * 12.0, y0 + water_h + rh * 0.35),
            NSPoint::new(base_x + lean * 24.0 + sway * 0.6, y0 + water_h + rh * 0.70),
        );
        stalk.setLineWidth(2.6);
        stalk.setLineCapStyle(NSLineCapStyle::Round);
        srgb(0.16, 0.30, 0.25, 0.92).setStroke();
        stalk.stroke();
        // Cute cattail head.
        srgb(0.36, 0.24, 0.17, 0.94).setFill();
        draw_oval(
            base_x + lean * 34.0 + sway,
            y0 + water_h + rh - 18.0,
            3.8,
            9.0,
        )
        .fill();
    }

    // Secondary floating lilypad on the right with a blooming pink lotus.
    let rp_x = x0 + w * 0.76;
    let rp_y = y0 + water_h * 0.42;
    let r_rip = 34.0 + (time * 1.3 + 0.8).sin() * 2.5;
    srgb(0.76, 0.96, 0.90, 0.24).setStroke();
    let rr = draw_oval(rp_x, rp_y, r_rip, 8.0);
    rr.setLineWidth(1.2);
    rr.stroke();
    srgb(0.33, 0.62, 0.40, 0.95).setFill();
    draw_oval(rp_x, rp_y, 28.0, 7.0).fill();
    draw_mini_lotus(rp_x + 4.0, rp_y + 4.0, 12.0, 1.0);

    // Floating firefly / mist motes.
    draw_drifting_dots(x0, y0, w, h, look_progress, (0.86, 0.98, 0.82));
    for &(fx, fy, phase) in &[(0.44, 0.50, 0.3), (0.60, 0.64, 2.2), (0.84, 0.48, 4.1)] {
        let glow = 0.4 + 0.6 * (time * 2.0 + phase).sin();
        srgb(0.98, 0.98, 0.72, 0.68 * glow).setFill();
        draw_oval(
            x0 + w * fx,
            y0 + h * fy + (time * 1.5 + phase).sin() * 3.0,
            2.4,
            2.4,
        )
        .fill();
    }

    // Boba resting calmly on his floating lilypad (NO branch!).
    let mut pose = make_scene_pose(time, mascot_blink);
    pose.show_perch = true;
    draw(x0 + w * 0.26, y0 + water_h * 0.52 + 44.0, 45.0, &pose);
}

pub(super) fn draw_menu_icon(paused: bool) {
    // Cute frog head with raised eye bumps.
    let outline = NSBezierPath::bezierPath();
    outline.moveToPoint(NSPoint::new(2.6, 7.6));
    outline.curveToPoint_controlPoint1_controlPoint2(
        NSPoint::new(4.2, 11.2),
        NSPoint::new(2.6, 9.8),
        NSPoint::new(3.2, 10.6),
    );
    outline.curveToPoint_controlPoint1_controlPoint2(
        NSPoint::new(8.1, 11.7),
        NSPoint::new(4.4, 14.8),
        NSPoint::new(8.1, 14.8),
    );
    outline.curveToPoint_controlPoint1_controlPoint2(
        NSPoint::new(9.9, 11.7),
        NSPoint::new(8.6, 11.9),
        NSPoint::new(9.4, 11.9),
    );
    outline.curveToPoint_controlPoint1_controlPoint2(
        NSPoint::new(13.8, 11.2),
        NSPoint::new(9.9, 14.8),
        NSPoint::new(13.6, 14.8),
    );
    outline.curveToPoint_controlPoint1_controlPoint2(
        NSPoint::new(15.4, 7.6),
        NSPoint::new(14.8, 10.6),
        NSPoint::new(15.4, 9.8),
    );
    outline.curveToPoint_controlPoint1_controlPoint2(
        NSPoint::new(9.0, 2.8),
        NSPoint::new(15.4, 4.2),
        NSPoint::new(12.8, 2.8),
    );
    outline.curveToPoint_controlPoint1_controlPoint2(
        NSPoint::new(2.6, 7.6),
        NSPoint::new(5.2, 2.8),
        NSPoint::new(2.6, 4.2),
    );
    outline.closePath();
    outline.setLineWidth(1.5);
    outline.setLineJoinStyle(NSLineJoinStyle::Round);
    outline.stroke();

    draw_menu_bar_eyes(6.1, 11.9, 12.1, 1.15, paused);

    let smile = NSBezierPath::bezierPath();
    smile.moveToPoint(NSPoint::new(6.2, 6.9));
    smile.curveToPoint_controlPoint1_controlPoint2(
        NSPoint::new(11.8, 6.9),
        NSPoint::new(7.8, 5.2),
        NSPoint::new(10.2, 5.2),
    );
    smile.setLineWidth(1.25);
    smile.setLineCapStyle(NSLineCapStyle::Round);
    smile.stroke();
}
