use objc2::AnyThread;
use objc2_app_kit::{NSBezierPath, NSGradient, NSLineCapStyle, NSLineJoinStyle};
use objc2_foundation::{NSPoint, NSRect};

use super::primitives::{
    draw_mascot_eye, draw_menu_bar_eyes, draw_oval, draw_soft_halo, draw_sparkle,
    draw_sparkles_if_active, srgb, with_ctx_transform, EyeStyle,
};
use super::scene_helpers::{
    draw_cloud, draw_drifting_dots, draw_hill, draw_sky_gradient, draw_sun_glow, make_scene_pose,
};
use super::{BreakTheme, MascotPose};

pub(super) const THEME: BreakTheme = BreakTheme {
    backdrop: (0.05, 0.09, 0.14, 0.74),
    card_top: (0.10, 0.16, 0.22, 0.90),
    card_bot: (0.07, 0.12, 0.17, 0.94),
    accent_ring: (0.96, 0.78, 0.46, 0.96),
    accent_dot: (1.0, 0.92, 0.72, 0.95),
    pill_bg: (0.13, 0.20, 0.28, 0.86),
    heading: "Look 20 Feet Away",
};

/// Draw Pipo the Owl centered at `(cx, cy)` with nominal body radius `r`.
pub(super) fn draw(cx: f64, cy: f64, r: f64, pose: &MascotPose) {
    let a = pose.alpha.clamp(0.0, 1.0);
    let gaze_x = pose.gaze_x.clamp(-1.0, 1.0);
    let gaze_y = pose.gaze_y.clamp(-1.0, 1.0);
    let blink = pose.blink.clamp(0.0, 1.0);

    if pose.show_soft_halo {
        draw_soft_halo(cx, cy, r, (0.45, 0.62, 0.72), a);
    }

    let body_sx = 1.0 - pose.breath * 0.35;
    let body_sy = 1.0 + pose.breath * 0.85;

    with_ctx_transform(cx, cy, pose.tilt, r * body_sx, r * body_sy, || {
        if pose.show_perch {
            draw_branch(a);
        } else {
            let shadow = draw_oval(0.0, -1.03, 0.64, 0.11);
            srgb(0.10, 0.14, 0.20, 0.18 * a).setFill();
            shadow.fill();
        }

        // === Ear tufts ===
        let tuft_sway = pose.ear_perk * 0.08 + pose.breath * 0.6;
        draw_ear_tuft(-1.0, tuft_sway, a);
        draw_ear_tuft(1.0, -tuft_sway, a);

        // === Wings ===
        draw_wing(-1.0, pose.wing_lift, a);
        draw_wing(1.0, pose.wing_lift, a);

        // === Plump owl body ===
        let body = NSBezierPath::bezierPath();
        body.moveToPoint(NSPoint::new(0.0, 0.96));
        body.curveToPoint_controlPoint1_controlPoint2(
            NSPoint::new(0.84, 0.34),
            NSPoint::new(0.56, 0.96),
            NSPoint::new(0.86, 0.72),
        );
        body.curveToPoint_controlPoint1_controlPoint2(
            NSPoint::new(0.72, -0.70),
            NSPoint::new(0.86, -0.18),
            NSPoint::new(0.88, -0.52),
        );
        body.curveToPoint_controlPoint1_controlPoint2(
            NSPoint::new(0.0, -0.96),
            NSPoint::new(0.54, -0.92),
            NSPoint::new(0.28, -0.96),
        );
        body.curveToPoint_controlPoint1_controlPoint2(
            NSPoint::new(-0.72, -0.70),
            NSPoint::new(-0.28, -0.96),
            NSPoint::new(-0.54, -0.92),
        );
        body.curveToPoint_controlPoint1_controlPoint2(
            NSPoint::new(-0.84, 0.34),
            NSPoint::new(-0.88, -0.52),
            NSPoint::new(-0.86, -0.18),
        );
        body.curveToPoint_controlPoint1_controlPoint2(
            NSPoint::new(0.0, 0.96),
            NSPoint::new(-0.86, 0.72),
            NSPoint::new(-0.56, 0.96),
        );
        body.closePath();

        let top_col = srgb(0.49, 0.65, 0.74, a);
        let bot_col = srgb(0.32, 0.46, 0.56, a);
        if let Some(grad) =
            NSGradient::initWithStartingColor_endingColor(NSGradient::alloc(), &top_col, &bot_col)
        {
            grad.drawInBezierPath_angle(&body, -90.0);
        } else {
            top_col.setFill();
            body.fill();
        }

        // Crown highlight.
        let crown = draw_oval(0.0, 0.73, 0.38, 0.14);
        srgb(0.70, 0.83, 0.89, 0.24 * a).setFill();
        crown.fill();

        // === Cream belly patch ===
        let belly = draw_oval(gaze_x * 0.04, -0.34, 0.58, 0.54);
        let belly_top = srgb(1.0, 0.97, 0.92, a);
        let belly_bot = srgb(0.96, 0.91, 0.83, a);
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

        // Delicate scalloped belly feathers.
        srgb(0.84, 0.76, 0.66, 0.65 * a).setStroke();
        let scallop_rows: &[(f64, &[f64])] = &[
            (-0.18, &[-0.22, 0.0, 0.22]),
            (-0.36, &[-0.31, -0.10, 0.10, 0.31]),
            (-0.54, &[-0.20, 0.0, 0.20]),
        ];
        for (ry, xs) in scallop_rows {
            for rx in *xs {
                let p = NSBezierPath::bezierPath();
                let sx = rx + gaze_x * 0.04;
                p.moveToPoint(NSPoint::new(sx - 0.075, *ry + 0.02));
                p.curveToPoint_controlPoint1_controlPoint2(
                    NSPoint::new(sx + 0.075, *ry + 0.02),
                    NSPoint::new(sx - 0.035, *ry - 0.05),
                    NSPoint::new(sx + 0.035, *ry - 0.05),
                );
                p.setLineWidth(0.026);
                p.setLineCapStyle(NSLineCapStyle::Round);
                p.stroke();
            }
        }

        srgb(0.20, 0.30, 0.38, 0.55 * a).setStroke();
        body.setLineWidth(0.032);
        body.stroke();

        // === Soft cream facial disc ===
        let face_shift_x = gaze_x * 0.10;
        let face_shift_y = gaze_y * 0.04;

        let disc_l = draw_oval(-0.31 + face_shift_x, 0.29 + face_shift_y, 0.35, 0.33);
        let disc_r = draw_oval(0.31 + face_shift_x, 0.29 + face_shift_y, 0.35, 0.33);
        let bridge = draw_oval(face_shift_x, 0.23 + face_shift_y, 0.22, 0.24);
        srgb(1.0, 0.985, 0.95, a).setFill();
        disc_l.fill();
        disc_r.fill();
        bridge.fill();

        // Eyebrow feather arches.
        srgb(0.41, 0.56, 0.65, 0.65 * a).setStroke();
        for side in [-1.0_f64, 1.0_f64] {
            let brow = NSBezierPath::bezierPath();
            let bx = side * 0.14 + face_shift_x;
            brow.moveToPoint(NSPoint::new(bx, 0.50 + face_shift_y));
            brow.curveToPoint_controlPoint1_controlPoint2(
                NSPoint::new(bx + side * 0.44, 0.52 + face_shift_y),
                NSPoint::new(bx + side * 0.16, 0.65 + face_shift_y),
                NSPoint::new(bx + side * 0.36, 0.63 + face_shift_y),
            );
            brow.setLineWidth(0.042);
            brow.setLineCapStyle(NSLineCapStyle::Round);
            brow.stroke();
        }

        // === Rosy blush cheeks ===
        let blush_alpha = (0.38 + blink * 0.22) * a;
        srgb(0.96, 0.62, 0.59, blush_alpha).setFill();
        draw_oval(-0.46 + face_shift_x, 0.05 + face_shift_y, 0.125, 0.068).fill();
        draw_oval(0.46 + face_shift_x, 0.05 + face_shift_y, 0.125, 0.068).fill();

        // === Big expressive owl eyes ===
        let eye_style = EyeStyle {
            socket_color: srgb(0.88, 0.82, 0.74, 0.65 * a),
            lid_color: srgb(1.0, 0.985, 0.95, a),
            iris_top: srgb(0.14, 0.17, 0.25, a),
            iris_bot: srgb(0.24, 0.36, 0.46, a),
            ink_color: srgb(0.18, 0.23, 0.31, a),
        };
        draw_mascot_eye(
            -0.30 + face_shift_x,
            0.29 + face_shift_y,
            0.215,
            gaze_x,
            gaze_y,
            blink,
            -1.0,
            a,
            &eye_style,
        );
        draw_mascot_eye(
            0.30 + face_shift_x,
            0.29 + face_shift_y,
            0.215,
            gaze_x,
            gaze_y,
            blink,
            1.0,
            a,
            &eye_style,
        );

        // === Honey-amber beak ===
        let bx = face_shift_x * 1.15;
        let by = 0.14 + face_shift_y;
        let beak = NSBezierPath::bezierPath();
        beak.moveToPoint(NSPoint::new(bx, by + 0.085));
        beak.curveToPoint_controlPoint1_controlPoint2(
            NSPoint::new(bx + 0.105, by + 0.02),
            NSPoint::new(bx + 0.075, by + 0.085),
            NSPoint::new(bx + 0.11, by + 0.055),
        );
        beak.curveToPoint_controlPoint1_controlPoint2(
            NSPoint::new(bx, by - 0.10),
            NSPoint::new(bx + 0.085, by - 0.035),
            NSPoint::new(bx + 0.03, by - 0.10),
        );
        beak.curveToPoint_controlPoint1_controlPoint2(
            NSPoint::new(bx - 0.105, by + 0.02),
            NSPoint::new(bx - 0.03, by - 0.10),
            NSPoint::new(bx - 0.085, by - 0.035),
        );
        beak.curveToPoint_controlPoint1_controlPoint2(
            NSPoint::new(bx, by + 0.085),
            NSPoint::new(bx - 0.11, by + 0.055),
            NSPoint::new(bx - 0.075, by + 0.085),
        );
        beak.closePath();

        let beak_top = srgb(0.98, 0.77, 0.36, a);
        let beak_bot = srgb(0.89, 0.58, 0.24, a);
        if let Some(grad) =
            NSGradient::initWithStartingColor_endingColor(NSGradient::alloc(), &beak_top, &beak_bot)
        {
            grad.drawInBezierPath_angle(&beak, -90.0);
        } else {
            beak_top.setFill();
            beak.fill();
        }
        srgb(1.0, 0.94, 0.78, 0.65 * a).setFill();
        draw_oval(bx - 0.022, by + 0.032, 0.032, 0.018).fill();

        // === Tucked honey-gold feet ===
        draw_foot(-0.27, -0.92, a);
        draw_foot(0.27, -0.92, a);

        draw_sparkles_if_active(pose, a);
    });
}

fn draw_ear_tuft(side: f64, sway: f64, a: f64) {
    let tuft = NSBezierPath::bezierPath();
    tuft.moveToPoint(NSPoint::new(side * 0.30, 0.82));
    tuft.curveToPoint_controlPoint1_controlPoint2(
        NSPoint::new(side * (0.76 + sway), 1.14),
        NSPoint::new(side * 0.48, 1.08),
        NSPoint::new(side * 0.68, 1.16),
    );
    tuft.curveToPoint_controlPoint1_controlPoint2(
        NSPoint::new(side * 0.74, 0.56),
        NSPoint::new(side * 0.82, 0.98),
        NSPoint::new(side * 0.82, 0.72),
    );
    tuft.closePath();

    srgb(0.36, 0.51, 0.61, a).setFill();
    tuft.fill();
    srgb(0.20, 0.30, 0.38, 0.45 * a).setStroke();
    tuft.setLineWidth(0.028);
    tuft.stroke();
}

fn draw_wing(side: f64, lift: f64, a: f64) {
    let angle = side * (-0.08 - lift * 0.42);
    with_ctx_transform(side * 0.70, 0.08, angle, 1.0, 1.0, || {
        let wing = NSBezierPath::bezierPath();
        wing.moveToPoint(NSPoint::new(0.0, 0.24));
        wing.curveToPoint_controlPoint1_controlPoint2(
            NSPoint::new(side * 0.34, -0.18),
            NSPoint::new(side * 0.28, 0.20),
            NSPoint::new(side * 0.40, 0.02),
        );
        wing.curveToPoint_controlPoint1_controlPoint2(
            NSPoint::new(side * 0.08, -0.72),
            NSPoint::new(side * 0.28, -0.44),
            NSPoint::new(side * 0.20, -0.66),
        );
        wing.curveToPoint_controlPoint1_controlPoint2(
            NSPoint::new(-side * 0.06, -0.35),
            NSPoint::new(-side * 0.02, -0.70),
            NSPoint::new(-side * 0.08, -0.52),
        );
        wing.closePath();

        let top_col = srgb(0.41, 0.56, 0.66, a);
        let bot_col = srgb(0.27, 0.39, 0.49, a);
        if let Some(grad) =
            NSGradient::initWithStartingColor_endingColor(NSGradient::alloc(), &top_col, &bot_col)
        {
            grad.drawInBezierPath_angle(&wing, -90.0);
        } else {
            top_col.setFill();
            wing.fill();
        }
        srgb(0.20, 0.30, 0.38, 0.50 * a).setStroke();
        wing.setLineWidth(0.028);
        wing.stroke();
    });
}

fn draw_foot(fx: f64, fy: f64, a: f64) {
    srgb(0.93, 0.67, 0.31, a).setFill();
    srgb(0.70, 0.46, 0.16, 0.55 * a).setStroke();
    for offset in [-0.075_f64, 0.0, 0.075_f64] {
        let toe = draw_oval(fx + offset, fy, 0.052, 0.072);
        toe.fill();
        toe.setLineWidth(0.018);
        toe.stroke();
    }
}

fn draw_branch(a: f64) {
    let branch = NSBezierPath::bezierPath();
    branch.moveToPoint(NSPoint::new(-1.35, -1.04));
    branch.curveToPoint_controlPoint1_controlPoint2(
        NSPoint::new(1.25, -0.94),
        NSPoint::new(-0.55, -0.88),
        NSPoint::new(0.45, -1.02),
    );
    branch.setLineWidth(0.16);
    branch.setLineCapStyle(NSLineCapStyle::Round);
    srgb(0.42, 0.30, 0.22, a).setStroke();
    branch.stroke();

    // Subtle warm top highlight on the branch.
    let hi = NSBezierPath::bezierPath();
    hi.moveToPoint(NSPoint::new(-1.28, -0.99));
    hi.curveToPoint_controlPoint1_controlPoint2(
        NSPoint::new(1.18, -0.89),
        NSPoint::new(-0.55, -0.83),
        NSPoint::new(0.45, -0.97),
    );
    hi.setLineWidth(0.04);
    hi.setLineCapStyle(NSLineCapStyle::Round);
    srgb(0.62, 0.47, 0.35, 0.55 * a).setStroke();
    hi.stroke();

    // Tiny cozy sage leaf sprig on the right of the branch.
    let leaf = NSBezierPath::bezierPath();
    leaf.moveToPoint(NSPoint::new(0.92, -0.90));
    leaf.curveToPoint_controlPoint1_controlPoint2(
        NSPoint::new(1.18, -0.72),
        NSPoint::new(0.94, -0.72),
        NSPoint::new(1.10, -0.68),
    );
    leaf.curveToPoint_controlPoint1_controlPoint2(
        NSPoint::new(0.92, -0.90),
        NSPoint::new(1.16, -0.86),
        NSPoint::new(1.02, -0.92),
    );
    leaf.closePath();
    srgb(0.48, 0.72, 0.56, a).setFill();
    leaf.fill();
}

/// Pipo the Owl — twilight pine hills, twinkling stars, and a cozy wooden branch.
pub(super) fn draw_scene(rect: NSRect, time: f64, mascot_blink: f64, look_progress: f64) {
    let (x0, y0, w, h) = (
        rect.origin.x,
        rect.origin.y,
        rect.size.width,
        rect.size.height,
    );
    draw_sky_gradient(
        rect,
        srgb(0.16, 0.26, 0.38, 1.0),
        srgb(0.88, 0.75, 0.66, 1.0),
    );

    let stars: &[(f64, f64, f64, f64)] = &[
        (0.14, 0.82, 3.0, 0.0),
        (0.28, 0.90, 2.2, 1.4),
        (0.46, 0.84, 3.4, 2.5),
        (0.62, 0.89, 2.4, 3.7),
        (0.84, 0.80, 2.8, 0.9),
        (0.36, 0.72, 1.9, 4.1),
        (0.73, 0.74, 2.1, 2.0),
    ];
    for &(sx, sy, sr, phase) in stars {
        let twinkle = 0.45 + 0.55 * (time * 1.8 + phase).sin();
        draw_sparkle(
            x0 + w * sx,
            y0 + h * sy,
            sr * (0.75 + 0.35 * twinkle),
            srgb(1.0, 0.97, 0.88, 0.80 * twinkle),
        );
    }

    draw_sun_glow(
        x0 + w * 0.77,
        y0 + h * 0.52 + (time * 0.35).sin() * 2.5,
        88.0,
        26.0,
        srgb(1.0, 0.92, 0.74, 0.56),
        srgb(1.0, 0.96, 0.84, 0.94),
    );

    let drift1 = ((time * 8.0) % (w + 140.0)) - 70.0;
    let drift2 = (((time * 5.0) + w * 0.52) % (w + 160.0)) - 80.0;
    draw_cloud(x0 + drift1, y0 + h * 0.69, 0.95, 0.40);
    draw_cloud(x0 + drift2, y0 + h * 0.60, 0.72, 0.30);

    draw_hill(
        x0,
        y0,
        w,
        h * 0.42,
        h * 0.13,
        srgb(0.36, 0.48, 0.59, 0.84),
        0.4,
    );
    draw_hill(
        x0,
        y0,
        w,
        h * 0.28,
        h * 0.10,
        srgb(0.24, 0.38, 0.47, 0.92),
        1.8,
    );

    // Distant pine tree silhouettes along the mid ridge.
    srgb(0.18, 0.29, 0.38, 0.92).setFill();
    for &(px, py, ph) in &[
        (0.58, 0.27, 26.0),
        (0.63, 0.25, 34.0),
        (0.69, 0.26, 23.0),
        (0.88, 0.28, 30.0),
        (0.93, 0.26, 22.0),
    ] {
        let tx = x0 + w * px;
        let ty = y0 + h * py;
        let pine = NSBezierPath::bezierPath();
        pine.moveToPoint(NSPoint::new(tx, ty + ph));
        pine.lineToPoint(NSPoint::new(tx + ph * 0.34, ty));
        pine.lineToPoint(NSPoint::new(tx - ph * 0.34, ty));
        pine.closePath();
        pine.fill();
    }

    draw_hill(
        x0,
        y0,
        w,
        h * 0.16,
        h * 0.06,
        srgb(0.14, 0.24, 0.31, 1.0),
        3.1,
    );
    draw_drifting_dots(x0, y0, w, h, look_progress, (1.0, 0.95, 0.82));

    // Full forest branch extending naturally from the left edge.
    let branch_y = y0 + h * 0.20;
    let branch = NSBezierPath::bezierPath();
    branch.moveToPoint(NSPoint::new(x0 - 12.0, branch_y + 10.0));
    branch.curveToPoint_controlPoint1_controlPoint2(
        NSPoint::new(x0 + w * 0.44, branch_y + 4.0),
        NSPoint::new(x0 + w * 0.14, branch_y + 1.0),
        NSPoint::new(x0 + w * 0.30, branch_y + 8.0),
    );
    branch.setLineWidth(14.0);
    branch.setLineCapStyle(NSLineCapStyle::Round);
    srgb(0.36, 0.25, 0.18, 1.0).setStroke();
    branch.stroke();

    let branch_hi = NSBezierPath::bezierPath();
    branch_hi.moveToPoint(NSPoint::new(x0 - 10.0, branch_y + 13.5));
    branch_hi.curveToPoint_controlPoint1_controlPoint2(
        NSPoint::new(x0 + w * 0.42, branch_y + 7.5),
        NSPoint::new(x0 + w * 0.14, branch_y + 4.5),
        NSPoint::new(x0 + w * 0.30, branch_y + 11.5),
    );
    branch_hi.setLineWidth(3.0);
    branch_hi.setLineCapStyle(NSLineCapStyle::Round);
    srgb(0.58, 0.44, 0.33, 0.62).setStroke();
    branch_hi.stroke();

    // Small sage leaves sprouting off the branch tip.
    for &(lx, ly, ang) in &[(0.39, 0.25, 0.5), (0.43, 0.22, -0.3)] {
        with_ctx_transform(x0 + w * lx, y0 + h * ly, ang, 1.0, 1.0, || {
            srgb(0.46, 0.70, 0.54, 0.96).setFill();
            draw_oval(8.0, 0.0, 9.0, 4.5).fill();
        });
    }

    let pose = make_scene_pose(time, mascot_blink);
    draw(x0 + w * 0.24, y0 + h * 0.44, 46.0, &pose);
}

pub(super) fn draw_menu_icon(paused: bool) {
    let head = NSBezierPath::bezierPath();
    head.moveToPoint(NSPoint::new(3.2, 14.8));
    head.lineToPoint(NSPoint::new(5.8, 13.0));
    head.curveToPoint_controlPoint1_controlPoint2(
        NSPoint::new(12.2, 13.0),
        NSPoint::new(7.8, 13.8),
        NSPoint::new(10.2, 13.8),
    );
    head.lineToPoint(NSPoint::new(14.8, 14.8));
    head.curveToPoint_controlPoint1_controlPoint2(
        NSPoint::new(15.2, 8.2),
        NSPoint::new(15.6, 12.2),
        NSPoint::new(15.6, 10.2),
    );
    head.curveToPoint_controlPoint1_controlPoint2(
        NSPoint::new(9.0, 2.4),
        NSPoint::new(14.6, 4.4),
        NSPoint::new(12.0, 2.4),
    );
    head.curveToPoint_controlPoint1_controlPoint2(
        NSPoint::new(2.8, 8.2),
        NSPoint::new(6.0, 2.4),
        NSPoint::new(3.4, 4.4),
    );
    head.curveToPoint_controlPoint1_controlPoint2(
        NSPoint::new(3.2, 14.8),
        NSPoint::new(2.4, 10.2),
        NSPoint::new(2.4, 12.2),
    );
    head.closePath();
    head.setLineWidth(1.55);
    head.setLineJoinStyle(NSLineJoinStyle::Round);
    head.stroke();

    draw_menu_bar_eyes(6.4, 11.6, 9.3, 1.55, paused);

    let beak = NSBezierPath::bezierPath();
    beak.moveToPoint(NSPoint::new(8.0, 7.2));
    beak.lineToPoint(NSPoint::new(10.0, 7.2));
    beak.lineToPoint(NSPoint::new(9.0, 5.4));
    beak.closePath();
    beak.fill();
}
