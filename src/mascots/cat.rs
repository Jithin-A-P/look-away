use std::f64::consts::PI;

use objc2::AnyThread;
use objc2_app_kit::{NSBezierPath, NSGradient, NSLineCapStyle, NSLineJoinStyle};
use objc2_foundation::{NSPoint, NSRect, NSSize};

use super::primitives::{
    draw_mascot_eye, draw_menu_bar_eyes, draw_oval, draw_soft_halo, draw_sparkle,
    draw_sparkles_if_active, srgb, with_ctx_transform, EyeStyle,
};
use super::scene_helpers::{draw_drifting_dots, draw_sky_gradient, draw_sun_glow, make_scene_pose};
use super::{BreakTheme, MascotPose};

pub(super) const THEME: BreakTheme = BreakTheme {
    backdrop: (0.11, 0.07, 0.10, 0.74),
    card_top: (0.19, 0.13, 0.16, 0.90),
    card_bot: (0.13, 0.09, 0.12, 0.94),
    accent_ring: (0.96, 0.66, 0.48, 0.96),
    accent_dot: (1.0, 0.85, 0.70, 0.95),
    pill_bg: (0.24, 0.15, 0.17, 0.86),
    heading: "Stretch Your Gaze",
};

/// Draw Momo the Cat — cozy ginger tabby with pink inner ears, whiskers, and swaying tail.
pub(super) fn draw(cx: f64, cy: f64, r: f64, pose: &MascotPose) {
    let a = pose.alpha.clamp(0.0, 1.0);
    let gaze_x = pose.gaze_x.clamp(-1.0, 1.0);
    let gaze_y = pose.gaze_y.clamp(-1.0, 1.0);
    let blink = pose.blink.clamp(0.0, 1.0);

    if pose.show_soft_halo {
        draw_soft_halo(cx, cy, r, (0.86, 0.59, 0.38), a);
    }

    let body_sx = 1.0 - pose.breath * 0.32;
    let body_sy = 1.0 + pose.breath * 0.80;

    with_ctx_transform(cx, cy, pose.tilt, r * body_sx, r * body_sy, || {
        if pose.show_perch {
            draw_cat_cushion(a);
        } else {
            let shadow = draw_oval(0.0, -1.03, 0.68, 0.11);
            srgb(0.18, 0.12, 0.08, 0.18 * a).setFill();
            shadow.fill();
        }

        // === Curled swaying tail behind torso ===
        let tail_sway = (pose.time * 2.1).sin() * 0.10 + pose.wing_lift * 0.24;
        with_ctx_transform(-0.56, -0.60, tail_sway, 1.0, 1.0, || {
            let tail = NSBezierPath::bezierPath();
            tail.moveToPoint(NSPoint::new(0.0, 0.0));
            tail.curveToPoint_controlPoint1_controlPoint2(
                NSPoint::new(-0.54, 0.42),
                NSPoint::new(-0.46, -0.10),
                NSPoint::new(-0.62, 0.18),
            );
            tail.curveToPoint_controlPoint1_controlPoint2(
                NSPoint::new(-0.42, 0.72),
                NSPoint::new(-0.48, 0.62),
                NSPoint::new(-0.48, 0.74),
            );
            tail.setLineWidth(0.24);
            tail.setLineCapStyle(NSLineCapStyle::Round);
            srgb(0.45, 0.26, 0.14, 0.52 * a).setStroke();
            tail.stroke();

            tail.setLineWidth(0.185);
            srgb(0.89, 0.57, 0.33, a).setStroke();
            tail.stroke();

            // Soft cream tail tip.
            srgb(1.0, 0.96, 0.90, a).setFill();
            draw_oval(-0.43, 0.70, 0.105, 0.105).fill();
        });

        // === Pointed triangular cat ears ===
        let ear_sway = pose.ear_perk * 0.09 + pose.breath * 0.4;
        for side in [-1.0_f64, 1.0_f64] {
            let angle = side * (-0.06 + ear_sway);
            with_ctx_transform(side * 0.46, 0.58, angle, 1.0, 1.0, || {
                let outer = NSBezierPath::bezierPath();
                outer.moveToPoint(NSPoint::new(-side * 0.26, -0.02));
                outer.curveToPoint_controlPoint1_controlPoint2(
                    NSPoint::new(side * 0.24, 0.52),
                    NSPoint::new(-side * 0.14, 0.34),
                    NSPoint::new(side * 0.12, 0.56),
                );
                outer.curveToPoint_controlPoint1_controlPoint2(
                    NSPoint::new(side * 0.36, -0.10),
                    NSPoint::new(side * 0.36, 0.42),
                    NSPoint::new(side * 0.40, 0.14),
                );
                outer.closePath();

                let ear_top = srgb(0.92, 0.61, 0.36, a);
                let ear_bot = srgb(0.80, 0.48, 0.26, a);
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

                // Soft blush pink inner ear.
                let inner = NSBezierPath::bezierPath();
                inner.moveToPoint(NSPoint::new(-side * 0.10, 0.04));
                inner.curveToPoint_controlPoint1_controlPoint2(
                    NSPoint::new(side * 0.16, 0.36),
                    NSPoint::new(-side * 0.02, 0.24),
                    NSPoint::new(side * 0.09, 0.38),
                );
                inner.curveToPoint_controlPoint1_controlPoint2(
                    NSPoint::new(side * 0.22, 0.01),
                    NSPoint::new(side * 0.24, 0.26),
                    NSPoint::new(side * 0.26, 0.10),
                );
                inner.closePath();
                srgb(0.97, 0.72, 0.71, 0.92 * a).setFill();
                inner.fill();

                srgb(0.45, 0.26, 0.14, 0.50 * a).setStroke();
                outer.setLineWidth(0.030);
                outer.stroke();
            });
        }

        // === Plump cozy cat body ===
        let body = NSBezierPath::bezierPath();
        body.moveToPoint(NSPoint::new(0.0, 0.86));
        body.curveToPoint_controlPoint1_controlPoint2(
            NSPoint::new(0.85, 0.26),
            NSPoint::new(0.56, 0.86),
            NSPoint::new(0.88, 0.62),
        );
        body.curveToPoint_controlPoint1_controlPoint2(
            NSPoint::new(0.76, -0.68),
            NSPoint::new(0.90, -0.18),
            NSPoint::new(0.90, -0.52),
        );
        body.curveToPoint_controlPoint1_controlPoint2(
            NSPoint::new(0.0, -0.94),
            NSPoint::new(0.56, -0.92),
            NSPoint::new(0.30, -0.94),
        );
        body.curveToPoint_controlPoint1_controlPoint2(
            NSPoint::new(-0.76, -0.68),
            NSPoint::new(-0.30, -0.94),
            NSPoint::new(-0.56, -0.92),
        );
        body.curveToPoint_controlPoint1_controlPoint2(
            NSPoint::new(-0.85, 0.26),
            NSPoint::new(-0.90, -0.52),
            NSPoint::new(-0.90, -0.18),
        );
        body.curveToPoint_controlPoint1_controlPoint2(
            NSPoint::new(0.0, 0.86),
            NSPoint::new(-0.88, 0.62),
            NSPoint::new(-0.56, 0.86),
        );
        body.closePath();

        let top_col = srgb(0.95, 0.69, 0.44, a);
        let bot_col = srgb(0.84, 0.52, 0.29, a);
        if let Some(grad) =
            NSGradient::initWithStartingColor_endingColor(NSGradient::alloc(), &top_col, &bot_col)
        {
            grad.drawInBezierPath_angle(&body, -90.0);
        } else {
            top_col.setFill();
            body.fill();
        }

        // Cream chest & belly patch.
        let belly = draw_oval(gaze_x * 0.04, -0.44, 0.54, 0.45);
        srgb(1.0, 0.96, 0.90, a).setFill();
        belly.fill();

        let face_shift_x = gaze_x * 0.10;
        let face_shift_y = gaze_y * 0.04;

        // Soft cream muzzle cushion.
        srgb(1.0, 0.97, 0.92, 0.95 * a).setFill();
        draw_oval(face_shift_x, 0.08 + face_shift_y, 0.34, 0.21).fill();

        // Cute warm tabby forehead stripes.
        srgb(0.70, 0.38, 0.19, 0.65 * a).setStroke();
        for &(sx, h) in &[(-0.14, 0.17), (0.0, 0.22), (0.14, 0.17)] {
            let st = NSBezierPath::bezierPath();
            let x = sx + face_shift_x * 0.65;
            st.moveToPoint(NSPoint::new(x, 0.80 + face_shift_y * 0.3));
            st.lineToPoint(NSPoint::new(x, 0.80 - h + face_shift_y * 0.3));
            st.setLineWidth(0.068);
            st.setLineCapStyle(NSLineCapStyle::Round);
            st.stroke();
        }

        // Subtle side tabby cheek stripes.
        for side in [-1.0_f64, 1.0_f64] {
            for dy in [0.18, 0.05] {
                let st = NSBezierPath::bezierPath();
                st.moveToPoint(NSPoint::new(side * 0.78, dy + 0.03));
                st.lineToPoint(NSPoint::new(side * 0.60, dy));
                st.setLineWidth(0.052);
                st.setLineCapStyle(NSLineCapStyle::Round);
                st.stroke();
            }
        }

        // Crisp soft outer outline.
        srgb(0.45, 0.26, 0.14, 0.52 * a).setStroke();
        body.setLineWidth(0.032);
        body.stroke();

        // === Rosy blush cheeks ===
        let blush_alpha = (0.40 + blink * 0.22) * a;
        srgb(0.97, 0.56, 0.56, blush_alpha).setFill();
        draw_oval(-0.46 + face_shift_x, 0.06 + face_shift_y, 0.12, 0.065).fill();
        draw_oval(0.46 + face_shift_x, 0.06 + face_shift_y, 0.12, 0.065).fill();

        // === Big expressive amber-espresso cat eyes ===
        let eye_style = EyeStyle {
            socket_color: srgb(0.98, 0.86, 0.72, 0.45 * a),
            lid_color: srgb(0.94, 0.68, 0.44, a),
            iris_top: srgb(0.18, 0.13, 0.10, a),
            iris_bot: srgb(0.42, 0.28, 0.14, a),
            ink_color: srgb(0.24, 0.15, 0.10, a),
        };
        draw_mascot_eye(
            -0.31 + face_shift_x,
            0.27 + face_shift_y,
            0.20,
            gaze_x,
            gaze_y,
            blink,
            -1.0,
            a,
            &eye_style,
        );
        draw_mascot_eye(
            0.31 + face_shift_x,
            0.27 + face_shift_y,
            0.20,
            gaze_x,
            gaze_y,
            blink,
            1.0,
            a,
            &eye_style,
        );

        // === Cute pink button nose + smiling 'w' mouth ===
        let nx = face_shift_x * 1.1;
        let ny = 0.14 + face_shift_y;
        let nose = NSBezierPath::bezierPath();
        nose.moveToPoint(NSPoint::new(nx - 0.065, ny + 0.03));
        nose.curveToPoint_controlPoint1_controlPoint2(
            NSPoint::new(nx + 0.065, ny + 0.03),
            NSPoint::new(nx - 0.025, ny + 0.055),
            NSPoint::new(nx + 0.025, ny + 0.055),
        );
        nose.curveToPoint_controlPoint1_controlPoint2(
            NSPoint::new(nx, ny - 0.042),
            NSPoint::new(nx + 0.065, ny - 0.01),
            NSPoint::new(nx + 0.02, ny - 0.042),
        );
        nose.curveToPoint_controlPoint1_controlPoint2(
            NSPoint::new(nx - 0.065, ny + 0.03),
            NSPoint::new(nx - 0.02, ny - 0.042),
            NSPoint::new(nx - 0.065, ny - 0.01),
        );
        nose.closePath();
        srgb(0.95, 0.56, 0.58, a).setFill();
        nose.fill();

        srgb(0.32, 0.20, 0.13, 0.88 * a).setStroke();
        for side in [-1.0_f64, 1.0_f64] {
            let mouth = NSBezierPath::bezierPath();
            mouth.moveToPoint(NSPoint::new(nx, ny - 0.036));
            mouth.curveToPoint_controlPoint1_controlPoint2(
                NSPoint::new(nx + side * 0.13, ny - 0.062),
                NSPoint::new(nx + side * 0.02, ny - 0.115),
                NSPoint::new(nx + side * 0.105, ny - 0.105),
            );
            mouth.setLineWidth(0.032);
            mouth.setLineCapStyle(NSLineCapStyle::Round);
            mouth.stroke();
        }

        // === Delicate whiskers ===
        srgb(0.45, 0.28, 0.18, 0.55 * a).setStroke();
        for side in [-1.0_f64, 1.0_f64] {
            for &(dy, tip_dy) in &[(0.03, 0.06), (-0.02, -0.02), (-0.07, -0.10)] {
                let wh = NSBezierPath::bezierPath();
                wh.moveToPoint(NSPoint::new(
                    face_shift_x + side * 0.50,
                    0.07 + face_shift_y + dy,
                ));
                wh.lineToPoint(NSPoint::new(
                    face_shift_x + side * 0.86,
                    0.07 + face_shift_y + tip_dy,
                ));
                wh.setLineWidth(0.024);
                wh.setLineCapStyle(NSLineCapStyle::Round);
                wh.stroke();
            }
        }

        // === Cute tucked cream paws ===
        for side in [-1.0_f64, 1.0_f64] {
            let px = side * 0.30;
            let py = -0.89 + pose.wing_lift * 0.04;
            let paw = draw_oval(px, py, 0.18, 0.115);
            srgb(1.0, 0.96, 0.90, a).setFill();
            paw.fill();
            srgb(0.45, 0.26, 0.14, 0.45 * a).setStroke();
            paw.setLineWidth(0.026);
            paw.stroke();
            for tx in [-0.055, 0.055] {
                let toe = NSBezierPath::bezierPath();
                toe.moveToPoint(NSPoint::new(px + tx, py - 0.095));
                toe.lineToPoint(NSPoint::new(px + tx, py - 0.025));
                toe.setLineWidth(0.020);
                toe.setLineCapStyle(NSLineCapStyle::Round);
                toe.stroke();
            }
        }

        draw_sparkles_if_active(pose, a);
    });
}

/// Plush terracotta-coral cushion perch for Momo the Cat.
fn draw_cat_cushion(a: f64) {
    // Soft ground shadow.
    srgb(0.18, 0.10, 0.09, 0.24 * a).setFill();
    draw_oval(0.0, -1.11, 1.10, 0.13).fill();

    let pillow = draw_oval(0.0, -0.96, 1.06, 0.23);
    let top_col = srgb(0.84, 0.45, 0.39, a);
    let bot_col = srgb(0.62, 0.30, 0.27, a);
    if let Some(grad) =
        NSGradient::initWithStartingColor_endingColor(NSGradient::alloc(), &top_col, &bot_col)
    {
        grad.drawInBezierPath_angle(&pillow, -90.0);
    } else {
        top_col.setFill();
        pillow.fill();
    }

    // Soft cream piping highlight along the upper edge.
    let piping = NSBezierPath::bezierPath();
    piping.moveToPoint(NSPoint::new(-0.92, -0.94));
    piping.curveToPoint_controlPoint1_controlPoint2(
        NSPoint::new(0.92, -0.94),
        NSPoint::new(-0.42, -0.78),
        NSPoint::new(0.42, -0.78),
    );
    piping.setLineWidth(0.036);
    piping.setLineCapStyle(NSLineCapStyle::Round);
    srgb(0.99, 0.89, 0.82, 0.65 * a).setStroke();
    piping.stroke();

    // Subtle side corner tassels.
    srgb(0.96, 0.78, 0.56, 0.90 * a).setFill();
    draw_oval(-1.05, -0.99, 0.085, 0.068).fill();
    draw_oval(1.05, -0.99, 0.085, 0.068).fill();

    srgb(0.38, 0.18, 0.17, 0.48 * a).setStroke();
    pillow.setLineWidth(0.030);
    pillow.stroke();
}

/// Momo the Cat — cozy golden-hour window sill with plush cushion, warm teacup & sunset rooftops.
pub(super) fn draw_scene(rect: NSRect, time: f64, mascot_blink: f64, look_progress: f64) {
    let (x0, y0, w, h) = (
        rect.origin.x,
        rect.origin.y,
        rect.size.width,
        rect.size.height,
    );
    draw_sky_gradient(
        rect,
        srgb(0.38, 0.24, 0.38, 1.0),
        srgb(0.99, 0.74, 0.54, 1.0),
    );

    // Warm sunset glow & low sun disc over the rooftops.
    draw_sun_glow(
        x0 + w * 0.74,
        y0 + h * 0.44 + (time * 0.3).sin() * 2.0,
        104.0,
        30.0,
        srgb(1.0, 0.80, 0.56, 0.62),
        srgb(1.0, 0.93, 0.76, 0.94),
    );

    // Peach-tinted sunset clouds.
    let drift1 = ((time * 7.5) % (w + 150.0)) - 75.0;
    let drift2 = (((time * 4.5) + w * 0.48) % (w + 150.0)) - 75.0;
    srgb(1.0, 0.86, 0.76, 0.46).setFill();
    draw_oval(x0 + drift1, y0 + h * 0.72, 30.0, 10.0).fill();
    draw_oval(x0 + drift1 - 18.0, y0 + h * 0.70, 18.0, 7.0).fill();
    draw_oval(x0 + drift2, y0 + h * 0.61, 24.0, 8.0).fill();

    // Soft twinkling evening stars high in the plum sky.
    for &(sx, sy, sr, phase) in &[
        (0.18, 0.86, 2.5, 0.4),
        (0.42, 0.89, 2.2, 1.9),
        (0.64, 0.84, 2.8, 3.1),
    ] {
        let tw = 0.45 + 0.55 * (time * 1.6 + phase).sin();
        draw_sparkle(
            x0 + w * sx,
            y0 + h * sy,
            sr * tw,
            srgb(1.0, 0.95, 0.88, 0.72 * tw),
        );
    }

    // Cozy distant rooftop skyline silhouettes.
    let sill_h = h * 0.19;
    let buildings: &[(f64, f64, f64)] = &[
        (0.0, 0.18, 0.50),
        (0.16, 0.14, 0.42),
        (0.28, 0.16, 0.47),
        (0.42, 0.14, 0.39),
        (0.54, 0.15, 0.44),
        (0.67, 0.13, 0.36),
        (0.79, 0.11, 0.49),
        (0.89, 0.12, 0.43),
    ];
    srgb(0.27, 0.18, 0.26, 0.92).setFill();
    for &(bx, bw, bh) in buildings {
        let r = NSRect::new(
            NSPoint::new(x0 + w * bx, y0 + sill_h - 4.0),
            NSSize::new(w * bw + 1.0, h * bh - sill_h + 4.0),
        );
        NSBezierPath::fillRect(r);
    }

    // Warm tiny lit apartment windows.
    srgb(1.0, 0.85, 0.56, 0.78).setFill();
    for &(wx, wy) in &[
        (0.46, 0.30),
        (0.50, 0.30),
        (0.48, 0.24),
        (0.59, 0.35),
        (0.62, 0.29),
        (0.83, 0.40),
        (0.83, 0.33),
        (0.93, 0.36),
        (0.93, 0.27),
    ] {
        NSBezierPath::fillRect(NSRect::new(
            NSPoint::new(x0 + w * wx, y0 + h * wy),
            NSSize::new(7.0, 9.0),
        ));
    }

    draw_drifting_dots(x0, y0, w, h, look_progress, (1.0, 0.90, 0.74));

    // Cozy warm wooden window sill ledge running across the foreground.
    let sill_rect = NSRect::new(NSPoint::new(x0, y0), NSSize::new(w, sill_h));
    draw_sky_gradient(
        sill_rect,
        srgb(0.46, 0.30, 0.22, 1.0),
        srgb(0.29, 0.18, 0.14, 1.0),
    );
    srgb(0.76, 0.56, 0.42, 0.55).setFill();
    NSBezierPath::fillRect(NSRect::new(
        NSPoint::new(x0, y0 + sill_h - 3.5),
        NSSize::new(w, 3.5),
    ));

    // Subtle dark wood window pane side pillars.
    srgb(0.22, 0.14, 0.13, 0.92).setFill();
    NSBezierPath::fillRect(NSRect::new(
        NSPoint::new(x0, y0 + sill_h),
        NSSize::new(14.0, h - sill_h),
    ));
    NSBezierPath::fillRect(NSRect::new(
        NSPoint::new(x0 + w - 14.0, y0 + sill_h),
        NSSize::new(14.0, h - sill_h),
    ));

    // Cozy steaming ceramic teacup sitting on the right side of the sill.
    let cup_x = x0 + w * 0.80;
    let cup_y = y0 + sill_h;
    srgb(0.95, 0.91, 0.86, 0.96).setFill();
    let cup = NSBezierPath::bezierPathWithRoundedRect_xRadius_yRadius(
        NSRect::new(
            NSPoint::new(cup_x - 14.0, cup_y - 2.0),
            NSSize::new(28.0, 22.0),
        ),
        6.0,
        6.0,
    );
    cup.fill();
    // Handle.
    let handle = draw_oval(cup_x + 15.0, cup_y + 9.0, 6.0, 6.5);
    srgb(0.95, 0.91, 0.86, 0.96).setStroke();
    handle.setLineWidth(3.0);
    handle.stroke();
    // Saucer.
    srgb(0.86, 0.78, 0.72, 0.96).setFill();
    draw_oval(cup_x, cup_y - 1.0, 20.0, 4.0).fill();
    // Gentle rising steam wisps.
    for i in 0..2 {
        let phase = (time * 0.9 + i as f64 * 0.5) % 1.0;
        let sx = cup_x - 4.0 + i as f64 * 8.0 + (phase * PI * 2.0).sin() * 3.0;
        let sy = cup_y + 24.0 + phase * 22.0;
        let steam = NSBezierPath::bezierPath();
        steam.moveToPoint(NSPoint::new(sx, sy));
        steam.curveToPoint_controlPoint1_controlPoint2(
            NSPoint::new(sx + 2.0, sy + 14.0),
            NSPoint::new(sx - 4.0, sy + 5.0),
            NSPoint::new(sx + 6.0, sy + 9.0),
        );
        steam.setLineWidth(2.0);
        steam.setLineCapStyle(NSLineCapStyle::Round);
        srgb(1.0, 0.96, 0.92, (1.0 - phase) * 0.45).setStroke();
        steam.stroke();
    }

    // Small terracotta potted plant on far left corner of the sill.
    let px = x0 + w * 0.08;
    let py = y0 + sill_h;
    srgb(0.76, 0.42, 0.32, 1.0).setFill();
    let pot = NSBezierPath::bezierPath();
    pot.moveToPoint(NSPoint::new(px - 12.0, py + 18.0));
    pot.lineToPoint(NSPoint::new(px + 12.0, py + 18.0));
    pot.lineToPoint(NSPoint::new(px + 9.0, py - 1.0));
    pot.lineToPoint(NSPoint::new(px - 9.0, py - 1.0));
    pot.closePath();
    pot.fill();
    for &(dx, dy, ang) in &[(-8.0, 26.0, 0.55), (0.0, 32.0, 0.0), (8.0, 26.0, -0.55)] {
        with_ctx_transform(px + dx, py + dy, ang, 1.0, 1.0, || {
            srgb(0.36, 0.58, 0.42, 0.96).setFill();
            draw_oval(0.0, 0.0, 5.5, 13.0).fill();
        });
    }

    // Plush cushion + Momo resting happily on the sill.
    let mut pose = make_scene_pose(time, mascot_blink);
    pose.show_perch = true;
    draw(x0 + w * 0.28, y0 + sill_h + 46.0, 44.0, &pose);
}

pub(super) fn draw_menu_icon(paused: bool) {
    let head = NSBezierPath::bezierPath();
    head.moveToPoint(NSPoint::new(3.6, 15.2));
    head.lineToPoint(NSPoint::new(6.4, 12.4));
    head.curveToPoint_controlPoint1_controlPoint2(
        NSPoint::new(11.6, 12.4),
        NSPoint::new(8.0, 12.8),
        NSPoint::new(10.0, 12.8),
    );
    head.lineToPoint(NSPoint::new(14.4, 15.2));
    head.lineToPoint(NSPoint::new(15.2, 9.0));
    head.curveToPoint_controlPoint1_controlPoint2(
        NSPoint::new(9.0, 2.8),
        NSPoint::new(15.2, 5.0),
        NSPoint::new(12.6, 2.8),
    );
    head.curveToPoint_controlPoint1_controlPoint2(
        NSPoint::new(2.8, 9.0),
        NSPoint::new(5.4, 2.8),
        NSPoint::new(2.8, 5.0),
    );
    head.closePath();
    head.setLineWidth(1.5);
    head.setLineJoinStyle(NSLineJoinStyle::Round);
    head.stroke();

    draw_menu_bar_eyes(6.6, 11.4, 8.6, 1.35, paused);

    // Cute triangle nose.
    let nose = NSBezierPath::bezierPath();
    nose.moveToPoint(NSPoint::new(8.2, 6.4));
    nose.lineToPoint(NSPoint::new(9.8, 6.4));
    nose.lineToPoint(NSPoint::new(9.0, 5.3));
    nose.closePath();
    nose.fill();

    // Delicate side whiskers.
    for side in [-1.0_f64, 1.0_f64] {
        for dy in [0.6, -0.8] {
            let w = NSBezierPath::bezierPath();
            w.moveToPoint(NSPoint::new(9.0 + side * 4.5, 6.0 + dy));
            w.lineToPoint(NSPoint::new(9.0 + side * 7.6, 6.1 + dy * 1.4));
            w.setLineWidth(1.0);
            w.setLineCapStyle(NSLineCapStyle::Round);
            w.stroke();
        }
    }
}
