use objc2::AnyThread;
use objc2_app_kit::{NSBezierPath, NSGradient, NSLineCapStyle};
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
    backdrop: (0.05, 0.10, 0.12, 0.73),
    card_top: (0.11, 0.18, 0.19, 0.90),
    card_bot: (0.08, 0.13, 0.15, 0.94),
    accent_ring: (0.97, 0.80, 0.44, 0.96),
    accent_dot: (1.0, 0.93, 0.72, 0.95),
    pill_bg: (0.14, 0.21, 0.20, 0.86),
    heading: "Look Into the Distance",
};

/// Draw Miso the Dog — warm honey-caramel pup with floppy ears, cream muzzle, coral collar & wagging tail.
pub(super) fn draw(cx: f64, cy: f64, r: f64, pose: &MascotPose) {
    let a = pose.alpha.clamp(0.0, 1.0);
    let gaze_x = pose.gaze_x.clamp(-1.0, 1.0);
    let gaze_y = pose.gaze_y.clamp(-1.0, 1.0);
    let blink = pose.blink.clamp(0.0, 1.0);

    if pose.show_soft_halo {
        draw_soft_halo(cx, cy, r, (0.86, 0.66, 0.36), a);
    }

    let body_sx = 1.0 - pose.breath * 0.30;
    let body_sy = 1.0 + pose.breath * 0.80;

    with_ctx_transform(cx, cy, pose.tilt, r * body_sx, r * body_sy, || {
        if pose.show_perch {
            draw_dog_mat(a);
        } else {
            let shadow = draw_oval(0.0, -1.03, 0.70, 0.11);
            srgb(0.20, 0.13, 0.08, 0.18 * a).setFill();
            shadow.fill();
        }

        // === Happy wagging fluffy tail behind the body ===
        let wag = (pose.time * 4.2).sin() * 0.14 + pose.wing_lift * 0.28;
        with_ctx_transform(-0.56, -0.58, wag, 1.0, 1.0, || {
            let tail = NSBezierPath::bezierPath();
            tail.moveToPoint(NSPoint::new(0.0, 0.0));
            tail.curveToPoint_controlPoint1_controlPoint2(
                NSPoint::new(-0.48, 0.44),
                NSPoint::new(-0.34, -0.06),
                NSPoint::new(-0.54, 0.22),
            );
            tail.curveToPoint_controlPoint1_controlPoint2(
                NSPoint::new(-0.28, 0.62),
                NSPoint::new(-0.44, 0.60),
                NSPoint::new(-0.34, 0.66),
            );
            tail.setLineWidth(0.25);
            tail.setLineCapStyle(NSLineCapStyle::Round);
            srgb(0.42, 0.26, 0.14, 0.50 * a).setStroke();
            tail.stroke();

            tail.setLineWidth(0.195);
            srgb(0.87, 0.60, 0.33, a).setStroke();
            tail.stroke();

            // Cream fluffy tail tip.
            srgb(1.0, 0.96, 0.89, a).setFill();
            draw_oval(-0.30, 0.60, 0.115, 0.105).fill();
        });

        // === Plump cozy pup body ===
        let body = NSBezierPath::bezierPath();
        body.moveToPoint(NSPoint::new(0.0, 0.86));
        body.curveToPoint_controlPoint1_controlPoint2(
            NSPoint::new(0.82, 0.26),
            NSPoint::new(0.56, 0.86),
            NSPoint::new(0.85, 0.64),
        );
        body.curveToPoint_controlPoint1_controlPoint2(
            NSPoint::new(0.77, -0.68),
            NSPoint::new(0.88, -0.18),
            NSPoint::new(0.90, -0.52),
        );
        body.curveToPoint_controlPoint1_controlPoint2(
            NSPoint::new(0.0, -0.94),
            NSPoint::new(0.58, -0.92),
            NSPoint::new(0.30, -0.94),
        );
        body.curveToPoint_controlPoint1_controlPoint2(
            NSPoint::new(-0.77, -0.68),
            NSPoint::new(-0.30, -0.94),
            NSPoint::new(-0.58, -0.92),
        );
        body.curveToPoint_controlPoint1_controlPoint2(
            NSPoint::new(-0.82, 0.26),
            NSPoint::new(-0.90, -0.52),
            NSPoint::new(-0.88, -0.18),
        );
        body.curveToPoint_controlPoint1_controlPoint2(
            NSPoint::new(0.0, 0.86),
            NSPoint::new(-0.85, 0.64),
            NSPoint::new(-0.56, 0.86),
        );
        body.closePath();

        let top_col = srgb(0.93, 0.71, 0.44, a);
        let bot_col = srgb(0.80, 0.53, 0.28, a);
        if let Some(grad) =
            NSGradient::initWithStartingColor_endingColor(NSGradient::alloc(), &top_col, &bot_col)
        {
            grad.drawInBezierPath_angle(&body, -90.0);
        } else {
            top_col.setFill();
            body.fill();
        }

        // Cream chest & belly patch.
        let belly = draw_oval(gaze_x * 0.04, -0.44, 0.55, 0.45);
        srgb(1.0, 0.96, 0.89, a).setFill();
        belly.fill();

        // Warm crown highlight tuft.
        srgb(0.98, 0.86, 0.67, 0.45 * a).setFill();
        draw_oval(0.0, 0.72, 0.30, 0.10).fill();

        // Subtle outer outline.
        srgb(0.42, 0.26, 0.14, 0.52 * a).setStroke();
        body.setLineWidth(0.032);
        body.stroke();

        // === Floppy rounded caramel ears resting snugly on sides ===
        let ear_sway = pose.ear_perk * 0.08 + (pose.time * 1.9).sin() * 0.025;
        for side in [-1.0_f64, 1.0_f64] {
            let angle = side * (0.28 + ear_sway);
            with_ctx_transform(side * 0.68, 0.58, angle, 1.0, 1.0, || {
                let ear = NSBezierPath::bezierPath();
                ear.moveToPoint(NSPoint::new(-side * 0.08, 0.14));
                ear.curveToPoint_controlPoint1_controlPoint2(
                    NSPoint::new(side * 0.30, -0.10),
                    NSPoint::new(side * 0.16, 0.24),
                    NSPoint::new(side * 0.34, 0.10),
                );
                ear.curveToPoint_controlPoint1_controlPoint2(
                    NSPoint::new(side * 0.16, -0.60),
                    NSPoint::new(side * 0.34, -0.34),
                    NSPoint::new(side * 0.28, -0.58),
                );
                ear.curveToPoint_controlPoint1_controlPoint2(
                    NSPoint::new(-side * 0.04, -0.32),
                    NSPoint::new(side * 0.04, -0.62),
                    NSPoint::new(-side * 0.06, -0.50),
                );
                ear.closePath();

                let ear_top = srgb(0.76, 0.47, 0.24, a);
                let ear_bot = srgb(0.60, 0.35, 0.17, a);
                if let Some(grad) = NSGradient::initWithStartingColor_endingColor(
                    NSGradient::alloc(),
                    &ear_top,
                    &ear_bot,
                ) {
                    grad.drawInBezierPath_angle(&ear, -90.0);
                } else {
                    ear_top.setFill();
                    ear.fill();
                }

                // Soft warm inner ear shadow.
                srgb(0.90, 0.64, 0.46, 0.42 * a).setFill();
                draw_oval(side * 0.12, -0.22, 0.095, 0.22).fill();

                srgb(0.40, 0.24, 0.13, 0.54 * a).setStroke();
                ear.setLineWidth(0.030);
                ear.stroke();
            });
        }

        // === Cozy coral-red collar & tiny golden tag ===
        let collar = NSBezierPath::bezierPath();
        collar.moveToPoint(NSPoint::new(-0.56, -0.18));
        collar.curveToPoint_controlPoint1_controlPoint2(
            NSPoint::new(0.56, -0.18),
            NSPoint::new(-0.24, -0.32),
            NSPoint::new(0.24, -0.32),
        );
        collar.setLineWidth(0.115);
        collar.setLineCapStyle(NSLineCapStyle::Round);
        srgb(0.84, 0.35, 0.31, a).setStroke();
        collar.stroke();

        // Collar subtle highlight.
        let chi = NSBezierPath::bezierPath();
        chi.moveToPoint(NSPoint::new(-0.50, -0.165));
        chi.curveToPoint_controlPoint1_controlPoint2(
            NSPoint::new(0.50, -0.165),
            NSPoint::new(-0.22, -0.295),
            NSPoint::new(0.22, -0.295),
        );
        chi.setLineWidth(0.025);
        chi.setLineCapStyle(NSLineCapStyle::Round);
        srgb(0.99, 0.68, 0.60, 0.65 * a).setStroke();
        chi.stroke();

        // Tiny dangling golden tag medallion.
        let tag_x = gaze_x * 0.08;
        let tag = draw_oval(tag_x, -0.38, 0.10, 0.10);
        srgb(0.98, 0.80, 0.34, a).setFill();
        tag.fill();
        srgb(0.68, 0.46, 0.14, 0.72 * a).setStroke();
        tag.setLineWidth(0.022);
        tag.stroke();
        srgb(1.0, 0.95, 0.75, 0.82 * a).setFill();
        draw_oval(tag_x - 0.028, -0.348, 0.032, 0.022).fill();

        let face_shift_x = gaze_x * 0.10;
        let face_shift_y = gaze_y * 0.04;

        // === Soft cream cheeks & muzzle ===
        srgb(1.0, 0.96, 0.89, 0.97 * a).setFill();
        draw_oval(face_shift_x, 0.07 + face_shift_y, 0.36, 0.23).fill();
        draw_oval(-0.29 + face_shift_x, 0.15 + face_shift_y, 0.26, 0.21).fill();
        draw_oval(0.29 + face_shift_x, 0.15 + face_shift_y, 0.26, 0.21).fill();

        // Signature cute Shiba cream eyebrow dots.
        srgb(1.0, 0.95, 0.86, 0.92 * a).setFill();
        draw_oval(-0.25 + face_shift_x, 0.56 + face_shift_y, 0.092, 0.056).fill();
        draw_oval(0.25 + face_shift_x, 0.56 + face_shift_y, 0.092, 0.056).fill();

        // Rosy blush cheeks.
        let blush_alpha = (0.38 + blink * 0.22) * a;
        srgb(0.96, 0.57, 0.55, blush_alpha).setFill();
        draw_oval(-0.46 + face_shift_x, 0.08 + face_shift_y, 0.12, 0.064).fill();
        draw_oval(0.46 + face_shift_x, 0.08 + face_shift_y, 0.12, 0.064).fill();

        // === Big glossy espresso-amber pup eyes ===
        let eye_style = EyeStyle {
            socket_color: srgb(0.95, 0.83, 0.68, 0.42 * a),
            lid_color: srgb(0.93, 0.71, 0.44, a),
            iris_top: srgb(0.16, 0.11, 0.08, a),
            iris_bot: srgb(0.36, 0.23, 0.14, a),
            ink_color: srgb(0.22, 0.14, 0.09, a),
        };
        draw_mascot_eye(
            -0.30 + face_shift_x,
            0.30 + face_shift_y,
            0.195,
            gaze_x,
            gaze_y,
            blink,
            -1.0,
            a,
            &eye_style,
        );
        draw_mascot_eye(
            0.30 + face_shift_x,
            0.30 + face_shift_y,
            0.195,
            gaze_x,
            gaze_y,
            blink,
            1.0,
            a,
            &eye_style,
        );

        // === Cute chocolate button nose & happy mouth with tiny tongue ===
        let nx = face_shift_x * 1.1;
        let ny = 0.145 + face_shift_y;

        // Tiny peek of happy pink tongue beneath smile.
        let tongue_h = 0.075 + blink * 0.025;
        let tongue = draw_oval(nx, ny - 0.125, 0.066, tongue_h);
        srgb(0.95, 0.54, 0.58, a).setFill();
        tongue.fill();
        srgb(0.42, 0.20, 0.18, 0.35 * a).setStroke();
        tongue.setLineWidth(0.018);
        tongue.stroke();

        // Rounded 'w' smile.
        srgb(0.26, 0.17, 0.11, 0.90 * a).setStroke();
        for side in [-1.0_f64, 1.0_f64] {
            let mouth = NSBezierPath::bezierPath();
            mouth.moveToPoint(NSPoint::new(nx, ny - 0.052));
            mouth.curveToPoint_controlPoint1_controlPoint2(
                NSPoint::new(nx + side * 0.14, ny - 0.072),
                NSPoint::new(nx + side * 0.025, ny - 0.13),
                NSPoint::new(nx + side * 0.115, ny - 0.118),
            );
            mouth.setLineWidth(0.032);
            mouth.setLineCapStyle(NSLineCapStyle::Round);
            mouth.stroke();
        }

        // Chocolate button nose.
        let nose = draw_oval(nx, ny, 0.095, 0.066);
        srgb(0.22, 0.14, 0.10, a).setFill();
        nose.fill();
        srgb(1.0, 1.0, 1.0, 0.65 * a).setFill();
        draw_oval(nx - 0.030, ny + 0.020, 0.026, 0.016).fill();

        // === Cute tucked cream paws ===
        for side in [-1.0_f64, 1.0_f64] {
            let px = side * 0.30;
            let py = -0.89 + pose.wing_lift * 0.04;
            let paw = draw_oval(px, py, 0.185, 0.115);
            srgb(1.0, 0.96, 0.89, a).setFill();
            paw.fill();
            srgb(0.42, 0.26, 0.14, 0.48 * a).setStroke();
            paw.setLineWidth(0.026);
            paw.stroke();
            for tx in [-0.055, 0.055] {
                let toe = NSBezierPath::bezierPath();
                toe.moveToPoint(NSPoint::new(px + tx, py - 0.092));
                toe.lineToPoint(NSPoint::new(px + tx, py - 0.025));
                toe.setLineWidth(0.020);
                toe.setLineCapStyle(NSLineCapStyle::Round);
                toe.stroke();
            }
        }

        draw_sparkles_if_active(pose, a);
    });
}

/// Cozy woven cream-and-coral picnic blanket / pet mat perch for Miso the Dog.
fn draw_dog_mat(a: f64) {
    srgb(0.16, 0.14, 0.10, 0.22 * a).setFill();
    draw_oval(0.0, -1.10, 1.12, 0.12).fill();

    let mat = draw_oval(0.0, -0.96, 1.08, 0.22);
    let top_col = srgb(0.95, 0.88, 0.76, a);
    let bot_col = srgb(0.82, 0.71, 0.57, a);
    if let Some(grad) =
        NSGradient::initWithStartingColor_endingColor(NSGradient::alloc(), &top_col, &bot_col)
    {
        grad.drawInBezierPath_angle(&mat, -90.0);
    } else {
        top_col.setFill();
        mat.fill();
    }

    // Matching coral-red woven stripe accent echoing Miso's collar.
    let stripe = draw_oval(0.0, -0.91, 0.90, 0.060);
    srgb(0.84, 0.37, 0.33, 0.80 * a).setFill();
    stripe.fill();

    // Soft teal-sage stitched trim arc across the front.
    let stitch = NSBezierPath::bezierPath();
    stitch.moveToPoint(NSPoint::new(-0.88, -0.97));
    stitch.curveToPoint_controlPoint1_controlPoint2(
        NSPoint::new(0.88, -0.97),
        NSPoint::new(-0.40, -1.12),
        NSPoint::new(0.40, -1.12),
    );
    stitch.setLineWidth(0.030);
    stitch.setLineCapStyle(NSLineCapStyle::Round);
    srgb(0.32, 0.52, 0.52, 0.68 * a).setStroke();
    stitch.stroke();

    srgb(0.42, 0.31, 0.22, 0.48 * a).setStroke();
    mat.setLineWidth(0.028);
    mat.stroke();
}

/// Miso the Dog — sunny late-afternoon park hill, wooden fence, distant oak trees & picnic mat.
pub(super) fn draw_scene(rect: NSRect, time: f64, mascot_blink: f64, look_progress: f64) {
    let (x0, y0, w, h) = (
        rect.origin.x,
        rect.origin.y,
        rect.size.width,
        rect.size.height,
    );
    draw_sky_gradient(
        rect,
        srgb(0.32, 0.56, 0.72, 1.0),
        srgb(0.99, 0.87, 0.66, 1.0),
    );

    draw_sun_glow(
        x0 + w * 0.78,
        y0 + h * 0.58 + (time * 0.35).sin() * 2.0,
        96.0,
        28.0,
        srgb(1.0, 0.90, 0.66, 0.60),
        srgb(1.0, 0.96, 0.82, 0.95),
    );

    let drift1 = ((time * 9.0) % (w + 150.0)) - 75.0;
    let drift2 = (((time * 5.8) + w * 0.50) % (w + 160.0)) - 80.0;
    draw_cloud(x0 + drift1, y0 + h * 0.75, 1.04, 0.58);
    draw_cloud(x0 + drift2, y0 + h * 0.63, 0.72, 0.45);

    // Distant sunny park hills.
    draw_hill(
        x0,
        y0,
        w,
        h * 0.42,
        h * 0.11,
        srgb(0.50, 0.68, 0.45, 0.88),
        0.3,
    );

    // Rounded distant park oak trees on the right ridge.
    for &(tx, ty, tr) in &[
        (0.60, 0.44, 18.0),
        (0.65, 0.42, 24.0),
        (0.87, 0.45, 22.0),
        (0.93, 0.42, 17.0),
    ] {
        let cx = x0 + w * tx;
        let cy = y0 + h * ty;
        srgb(0.36, 0.26, 0.19, 0.85).setFill();
        NSBezierPath::fillRect(NSRect::new(
            NSPoint::new(cx - 2.5, cy - 18.0),
            NSSize::new(5.0, 18.0),
        ));
        srgb(0.33, 0.54, 0.34, 0.95).setFill();
        draw_oval(cx, cy + 2.0, tr, tr * 0.82).fill();
        srgb(0.45, 0.67, 0.41, 0.75).setFill();
        draw_oval(cx + tr * 0.2, cy + tr * 0.2, tr * 0.55, tr * 0.45).fill();
    }

    draw_hill(
        x0,
        y0,
        w,
        h * 0.30,
        h * 0.08,
        srgb(0.38, 0.59, 0.37, 0.96),
        1.9,
    );

    // Gentle wooden split-rail park fence curving across mid-ground.
    srgb(0.84, 0.74, 0.62, 0.78).setStroke();
    for rail_off in [12.0, 21.0] {
        let rail = NSBezierPath::bezierPath();
        rail.moveToPoint(NSPoint::new(x0 + w * 0.46, y0 + h * 0.29 + rail_off));
        rail.curveToPoint_controlPoint1_controlPoint2(
            NSPoint::new(x0 + w * 0.98, y0 + h * 0.27 + rail_off),
            NSPoint::new(x0 + w * 0.64, y0 + h * 0.34 + rail_off),
            NSPoint::new(x0 + w * 0.82, y0 + h * 0.25 + rail_off),
        );
        rail.setLineWidth(2.6);
        rail.stroke();
    }
    srgb(0.76, 0.66, 0.54, 0.86).setFill();
    for &(fx, fy) in &[(0.50, 0.30), (0.62, 0.32), (0.74, 0.29), (0.86, 0.27)] {
        NSBezierPath::fillRect(NSRect::new(
            NSPoint::new(x0 + w * fx - 2.2, y0 + h * fy),
            NSSize::new(4.4, 28.0),
        ));
    }

    draw_hill(
        x0,
        y0,
        w,
        h * 0.17,
        h * 0.05,
        srgb(0.28, 0.48, 0.31, 1.0),
        3.3,
    );
    draw_drifting_dots(x0, y0, w, h, look_progress, (1.0, 0.94, 0.74));

    let mut pose = make_scene_pose(time, mascot_blink);
    pose.show_perch = true;
    draw(x0 + w * 0.25, y0 + h * 0.42, 44.0, &pose);
}

pub(super) fn draw_menu_icon(paused: bool) {
    // Cute floppy rounded pup ears on both sides.
    for &(cx, angle) in &[(3.2_f64, -0.30), (14.8_f64, 0.30)] {
        with_ctx_transform(cx, 9.2, angle, 1.0, 1.0, || {
            let ear = draw_oval(0.0, -1.6, 1.85, 3.3);
            ear.setLineWidth(1.4);
            ear.stroke();
        });
    }

    // Rounded friendly pup head.
    let face = draw_oval(9.0, 8.8, 4.9, 4.7);
    face.setLineWidth(1.5);
    face.stroke();

    draw_menu_bar_eyes(7.0, 11.0, 9.9, 1.2, paused);

    // Rounded button nose.
    draw_oval(9.0, 7.2, 1.15, 0.8).fill();

    // Tiny happy smile curve.
    let smile = NSBezierPath::bezierPath();
    smile.moveToPoint(NSPoint::new(7.4, 5.8));
    smile.curveToPoint_controlPoint1_controlPoint2(
        NSPoint::new(10.6, 5.8),
        NSPoint::new(8.2, 4.9),
        NSPoint::new(9.8, 4.9),
    );
    smile.setLineWidth(1.1);
    smile.setLineCapStyle(NSLineCapStyle::Round);
    smile.stroke();
}
