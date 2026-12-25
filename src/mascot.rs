use std::f64::consts::PI;

use objc2::rc::Retained;
use objc2::AnyThread;
use objc2_app_kit::{
    NSBezierPath, NSColor, NSFont, NSFontAttributeName, NSFontWeightMedium, NSFontWeightSemibold,
    NSForegroundColorAttributeName, NSGradient, NSGraphicsContext, NSImage, NSLineCapStyle,
    NSLineJoinStyle, NSStringDrawing,
};
use objc2_core_foundation::{CGFloat, CGPoint, CGRect, CGSize};
use objc2_core_graphics::CGContext;
use objc2_foundation::{NSDictionary, NSPoint, NSRect, NSSize, NSString};

/// Pose parameters driving Pipo the Owl's smooth procedural animation.
#[derive(Debug, Clone, Copy)]
pub struct OwlPose {
    /// `0.0` = eyes wide open, `1.0` = full happy blink squeeze.
    pub blink: f64,
    /// Horizontal gaze/head-turn offset in `-1.0..=1.0`.
    pub gaze_x: f64,
    /// Vertical gaze/head-turn offset in `-1.0..=1.0`.
    pub gaze_y: f64,
    /// Wing lift/flutter in `0.0..=1.0`.
    pub wing_lift: f64,
    /// Body breathing scale factor offset (e.g. `-0.02..=0.03`).
    pub breath: f64,
    /// Subtle ear tuft perk/sway in `-1.0..=1.0`.
    pub ear_perk: f64,
    /// Whole-body tilt in radians.
    pub tilt: f64,
    /// Extra glow/sparkle intensity around Pipo (`0.0..=1.0`).
    pub sparkle: f64,
    /// Global alpha multiplier (`0.0..=1.0`).
    pub alpha: f64,
    /// Whether to draw the little wooden perch branch under Pipo's feet.
    pub show_branch: bool,
    /// Whether to show the subtle corner glow/backdrop badge behind Pipo.
    pub show_soft_halo: bool,
    /// Animation phase time in seconds for sparkles/twinkles.
    pub time: f64,
}

impl Default for OwlPose {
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
            show_branch: false,
            show_soft_halo: false,
            time: 0.0,
        }
    }
}

fn srgb(r: f64, g: f64, b: f64, a: f64) -> Retained<NSColor> {
    NSColor::colorWithSRGBRed_green_blue_alpha(r, g, b, a)
}

fn with_ctx_transform<F: FnOnce()>(tx: f64, ty: f64, angle: f64, sx: f64, sy: f64, f: F) {
    let ctx = NSGraphicsContext::currentContext();
    if let Some(ref c) = ctx {
        c.saveGraphicsState();
        let cg = c.CGContext();
        CGContext::translate_ctm(Some(&cg), tx, ty);
        if angle.abs() > 1e-6 {
            CGContext::rotate_ctm(Some(&cg), angle);
        }
        if (sx - 1.0).abs() > 1e-6 || (sy - 1.0).abs() > 1e-6 {
            CGContext::scale_ctm(Some(&cg), sx, sy);
        }
        f();
        c.restoreGraphicsState();
    }
}

fn draw_oval(cx: f64, cy: f64, rx: f64, ry: f64) -> Retained<NSBezierPath> {
    NSBezierPath::bezierPathWithOvalInRect(NSRect::new(
        NSPoint::new(cx - rx, cy - ry),
        NSSize::new(rx * 2.0, ry * 2.0),
    ))
}

/// Draw Pipo the Owl centered at `(cx, cy)` with nominal body radius `r` (total height ~`2.5 * r`).
pub fn draw_owl(cx: f64, cy: f64, r: f64, pose: &OwlPose) {
    if pose.alpha <= 0.005 {
        return;
    }

    let a = pose.alpha.clamp(0.0, 1.0);
    let gaze_x = pose.gaze_x.clamp(-1.0, 1.0);
    let gaze_y = pose.gaze_y.clamp(-1.0, 1.0);
    let blink = pose.blink.clamp(0.0, 1.0);

    // Optional soft frosted glow halo so Pipo reads effortlessly on both light & dark wallpapers.
    if pose.show_soft_halo {
        let halo_r = r * 1.48;
        let halo = draw_oval(cx, cy + r * 0.04, halo_r, halo_r * 0.96);
        let center_col = srgb(0.99, 0.97, 0.93, 0.28 * a);
        let edge_col = srgb(0.45, 0.62, 0.72, 0.0);
        if let Some(grad) = NSGradient::initWithStartingColor_endingColor(
            NSGradient::alloc(),
            &center_col,
            &edge_col,
        ) {
            grad.drawInBezierPath_relativeCenterPosition(&halo, NSPoint::new(0.0, 0.0));
        }
    }

    let body_sx = 1.0 - pose.breath * 0.35;
    let body_sy = 1.0 + pose.breath * 0.85;

    with_ctx_transform(cx, cy, pose.tilt, r * body_sx, r * body_sy, || {
        // Branch perch drawn behind feet.
        if pose.show_branch {
            draw_branch(a);
        } else {
            // Soft floating shadow underneath Pipo.
            let shadow = draw_oval(0.0, -1.03, 0.64, 0.11);
            srgb(0.10, 0.14, 0.20, 0.18 * a).setFill();
            shadow.fill();
        }

        // === Ear tufts ===
        let tuft_sway = pose.ear_perk * 0.08 + pose.breath * 0.6;
        draw_ear_tuft(-1.0, tuft_sway, a);
        draw_ear_tuft(1.0, -tuft_sway, a);

        // === Wings (behind torso silhouette edge) ===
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

        // Cozy sage-slate gradient plumage.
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

        // Subtle soft head crown highlight.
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

        // Delicate scalloped belly feathers (adds tons of handcrafted charm!).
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

        // Subtle outer body outline for crisp contrast against busy wallpapers.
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

        // Soft warm eyebrow arch feather tufts above the facial disc.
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

        // === Cute rosy blush cheeks ===
        let blush_alpha = (0.38 + blink * 0.22) * a;
        srgb(0.96, 0.62, 0.59, blush_alpha).setFill();
        draw_oval(-0.46 + face_shift_x, 0.05 + face_shift_y, 0.125, 0.068).fill();
        draw_oval(0.46 + face_shift_x, 0.05 + face_shift_y, 0.125, 0.068).fill();

        // === Big expressive owl eyes ===
        draw_owl_eye(
            -0.30 + face_shift_x,
            0.29 + face_shift_y,
            0.215,
            gaze_x,
            gaze_y,
            blink,
            -1.0,
            a,
        );
        draw_owl_eye(
            0.30 + face_shift_x,
            0.29 + face_shift_y,
            0.215,
            gaze_x,
            gaze_y,
            blink,
            1.0,
            a,
        );

        // === Cozy honey-amber beak ===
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
        if let Some(grad) = NSGradient::initWithStartingColor_endingColor(
            NSGradient::alloc(),
            &beak_top,
            &beak_bot,
        ) {
            grad.drawInBezierPath_angle(&beak, -90.0);
        } else {
            beak_top.setFill();
            beak.fill();
        }
        // Tiny shine on beak.
        srgb(1.0, 0.94, 0.78, 0.65 * a).setFill();
        draw_oval(bx - 0.022, by + 0.032, 0.032, 0.018).fill();

        // === Cute tucked honey-gold feet ===
        draw_foot(-0.27, -0.92, a);
        draw_foot(0.27, -0.92, a);

        // === Sparkle twinkles (during happy blink / gentle cue) ===
        if pose.sparkle > 0.02 {
            let s = pose.sparkle.clamp(0.0, 1.0);
            let pulse = 0.8 + 0.2 * (pose.time * 6.0).sin();
            draw_sparkle(0.92, 0.68, 0.14 * s * pulse, srgb(1.0, 0.92, 0.58, 0.92 * s * a));
            draw_sparkle(
                -0.96,
                0.42,
                0.10 * s * (1.1 - 0.2 * pulse),
                srgb(0.75, 0.93, 0.98, 0.88 * s * a),
            );
            draw_sparkle(0.72, 0.96, 0.08 * s * pulse, srgb(1.0, 0.82, 0.78, 0.85 * s * a));
        }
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
        if let Some(grad) = NSGradient::initWithStartingColor_endingColor(
            NSGradient::alloc(),
            &top_col,
            &bot_col,
        ) {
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

#[allow(clippy::too_many_arguments)]
fn draw_owl_eye(
    ex: f64,
    ey: f64,
    er: f64,
    gaze_x: f64,
    gaze_y: f64,
    blink: f64,
    side: f64,
    a: f64,
) {
    // Subtle outer eye socket ring.
    srgb(0.88, 0.82, 0.74, 0.65 * a).setFill();
    draw_oval(ex, ey, er * 1.09, er * 1.09).fill();

    // When mostly closed (> 0.80), draw a super adorable curved smiling blink arc!
    if blink >= 0.80 {
        // Fill closed eyelid softly with face cream.
        srgb(1.0, 0.985, 0.95, a).setFill();
        draw_oval(ex, ey, er * 1.02, er * 1.02).fill();

        let squeeze = (blink - 0.80) / 0.20;
        let arc_dip = -er * (0.28 + squeeze * 0.14);
        let closed = NSBezierPath::bezierPath();
        closed.moveToPoint(NSPoint::new(ex - er * 0.88, ey + er * 0.06));
        closed.curveToPoint_controlPoint1_controlPoint2(
            NSPoint::new(ex + er * 0.88, ey + er * 0.06),
            NSPoint::new(ex - er * 0.36, ey + arc_dip),
            NSPoint::new(ex + er * 0.36, ey + arc_dip),
        );
        closed.setLineWidth(0.052);
        closed.setLineCapStyle(NSLineCapStyle::Round);
        srgb(0.18, 0.23, 0.31, a).setStroke();
        closed.stroke();

        // Two tiny cute outer eyelashes.
        for lash in 0..2 {
            let l = NSBezierPath::bezierPath();
            let lx = ex + side * er * (0.72 + lash as f64 * 0.14);
            let ly = ey + er * (0.04 - lash as f64 * 0.06);
            l.moveToPoint(NSPoint::new(lx, ly));
            l.lineToPoint(NSPoint::new(lx + side * 0.058, ly - 0.042 - lash as f64 * 0.015));
            l.setLineWidth(0.032);
            l.setLineCapStyle(NSLineCapStyle::Round);
            l.stroke();
        }
        return;
    }

    // Open or partially closing eye clipped inside the circle.
    let ctx = NSGraphicsContext::currentContext();
    if let Some(ref c) = ctx {
        c.saveGraphicsState();
    }
    let eye_clip = draw_oval(ex, ey, er, er);
    eye_clip.addClip();

    // Crisp warm sclera behind iris.
    srgb(0.99, 0.99, 1.0, a).setFill();
    eye_clip.fill();

    let iris_x = ex + gaze_x * er * 0.34;
    let iris_y = ey + gaze_y * er * 0.28;
    let iris_r = er * 0.86;

    // Deep glossy espresso-navy eye gradient.
    let iris = draw_oval(iris_x, iris_y, iris_r, iris_r);
    let iris_top = srgb(0.14, 0.17, 0.25, a);
    let iris_bot = srgb(0.24, 0.36, 0.46, a);
    if let Some(grad) = NSGradient::initWithStartingColor_endingColor(
        NSGradient::alloc(),
        &iris_top,
        &iris_bot,
    ) {
        grad.drawInBezierPath_angle(&iris, -90.0);
    } else {
        iris_top.setFill();
        iris.fill();
    }

    // Darker pupil center.
    srgb(0.08, 0.10, 0.15, a).setFill();
    draw_oval(iris_x, iris_y, iris_r * 0.56, iris_r * 0.56).fill();

    // Glossy specular highlights (make Pipo come alive!).
    srgb(1.0, 1.0, 1.0, 0.96 * a).setFill();
    draw_oval(iris_x - iris_r * 0.28, iris_y + iris_r * 0.30, iris_r * 0.26, iris_r * 0.22).fill();
    srgb(1.0, 1.0, 1.0, 0.82 * a).setFill();
    draw_oval(iris_x + iris_r * 0.28, iris_y - iris_r * 0.26, iris_r * 0.11, iris_r * 0.11).fill();

    // Animated upper & lower eyelids closing during blink.
    if blink > 0.01 {
        let cover = blink / 0.80;
        let lid_col = srgb(1.0, 0.985, 0.95, a);
        lid_col.setFill();

        let top_y = ey + er - (er * 1.45 * cover);
        let top_lid = NSBezierPath::bezierPathWithRect(NSRect::new(
            NSPoint::new(ex - er * 1.2, top_y),
            NSSize::new(er * 2.4, er * 2.0),
        ));
        top_lid.fill();

        let bot_y = ey - er + (er * 0.65 * cover);
        let bot_lid = NSBezierPath::bezierPathWithRect(NSRect::new(
            NSPoint::new(ex - er * 1.2, bot_y - er * 2.0),
            NSSize::new(er * 2.4, er * 2.0),
        ));
        bot_lid.fill();

        // Crisp eyelid edge line.
        srgb(0.18, 0.23, 0.31, a).setStroke();
        let line = NSBezierPath::bezierPath();
        line.moveToPoint(NSPoint::new(ex - er, top_y));
        line.lineToPoint(NSPoint::new(ex + er, top_y));
        line.setLineWidth(0.042);
        line.stroke();
    }

    if let Some(ref c) = ctx {
        c.restoreGraphicsState();
    }
}

fn draw_sparkle(cx: f64, cy: f64, size: f64, color: Retained<NSColor>) {
    let p = NSBezierPath::bezierPath();
    let inner = size * 0.28;
    p.moveToPoint(NSPoint::new(cx, cy + size));
    p.curveToPoint_controlPoint1_controlPoint2(
        NSPoint::new(cx + size, cy),
        NSPoint::new(cx + inner * 0.35, cy + inner),
        NSPoint::new(cx + inner, cy + inner * 0.35),
    );
    p.curveToPoint_controlPoint1_controlPoint2(
        NSPoint::new(cx, cy - size),
        NSPoint::new(cx + inner, cy - inner * 0.35),
        NSPoint::new(cx + inner * 0.35, cy - inner),
    );
    p.curveToPoint_controlPoint1_controlPoint2(
        NSPoint::new(cx - size, cy),
        NSPoint::new(cx - inner * 0.35, cy - inner),
        NSPoint::new(cx - inner, cy - inner * 0.35),
    );
    p.curveToPoint_controlPoint1_controlPoint2(
        NSPoint::new(cx, cy + size),
        NSPoint::new(cx - inner, cy + inner * 0.35),
        NSPoint::new(cx - inner * 0.35, cy + inner),
    );
    p.closePath();
    color.setFill();
    p.fill();
}

/// Draw the tiny "BLINK" pill label below Pipo on the peek-in overlay.
pub fn draw_blink_badge(cx: f64, cy: f64, alpha: f64) {
    if alpha <= 0.02 {
        return;
    }
    let w = 68.0;
    let h = 21.0;
    let rect = NSRect::new(NSPoint::new(cx - w / 2.0, cy - h / 2.0), NSSize::new(w, h));
    let pill = NSBezierPath::bezierPathWithRoundedRect_xRadius_yRadius(rect, h / 2.0, h / 2.0);
    srgb(0.14, 0.21, 0.28, 0.84 * alpha).setFill();
    pill.fill();
    srgb(1.0, 1.0, 1.0, 0.22 * alpha).setStroke();
    pill.setLineWidth(1.0);
    pill.stroke();

    let text = NSString::from_str("Blink");
    let font = NSFont::systemFontOfSize_weight(11.5, unsafe { NSFontWeightSemibold });
    let color = srgb(0.99, 0.96, 0.90, 0.96 * alpha);
    let attrs = NSDictionary::from_slices(
        unsafe { &[NSFontAttributeName, NSForegroundColorAttributeName] },
        &[font.as_ref(), color.as_ref()],
    );
    let size = unsafe { text.sizeWithAttributes(Some(&attrs)) };
    let draw_pt = NSPoint::new(cx - size.width / 2.0, cy - size.height / 2.0 + 0.5);
    unsafe {
        text.drawAtPoint_withAttributes(draw_pt, Some(&attrs));
    }
}

/// Draw the serene rounded-rectangle horizon landscape used inside the Look-Away break card.
pub fn draw_horizon_scene(rect: NSRect, time: f64, owl_blink: f64, look_progress: f64) {
    let ctx = NSGraphicsContext::currentContext();
    if let Some(ref c) = ctx {
        c.saveGraphicsState();
    }

    let radius = 22.0;
    let clip = NSBezierPath::bezierPathWithRoundedRect_xRadius_yRadius(rect, radius, radius);
    clip.addClip();

    let x0 = rect.origin.x;
    let y0 = rect.origin.y;
    let w = rect.size.width;
    let h = rect.size.height;

    // Calm dusk-to-dawn sky gradient.
    let sky_top = srgb(0.20, 0.33, 0.44, 1.0);
    let sky_bot = srgb(0.96, 0.84, 0.72, 1.0);
    if let Some(grad) =
        NSGradient::initWithStartingColor_endingColor(NSGradient::alloc(), &sky_top, &sky_bot)
    {
        grad.drawInRect_angle(rect, -90.0);
    }

    // Soft twinkling stars in the upper sky.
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
            srgb(1.0, 0.97, 0.88, 0.75 * twinkle),
        );
    }

    // Warm distant sun halo on the right horizon (invites your eyes far away!).
    let sun_cx = x0 + w * 0.76;
    let sun_cy = y0 + h * 0.48 + (time * 0.35).sin() * 3.0;
    let sun_glow = draw_oval(sun_cx, sun_cy, 92.0, 92.0);
    if let Some(grad) = NSGradient::initWithStartingColor_endingColor(
        NSGradient::alloc(),
        &srgb(1.0, 0.91, 0.72, 0.58),
        &srgb(1.0, 0.84, 0.66, 0.0),
    ) {
        grad.drawInBezierPath_relativeCenterPosition(&sun_glow, NSPoint::new(0.0, 0.0));
    }
    srgb(1.0, 0.95, 0.80, 0.94).setFill();
    draw_oval(sun_cx, sun_cy, 29.0, 29.0).fill();

    // Soft drifting clouds.
    let drift1 = ((time * 9.0) % (w + 140.0)) - 70.0;
    let drift2 = (((time * 5.5) + w * 0.55) % (w + 160.0)) - 80.0;
    draw_cloud(x0 + drift1, y0 + h * 0.68, 1.0, 0.45);
    draw_cloud(x0 + drift2, y0 + h * 0.58, 0.76, 0.35);

    // Distant misty mountains (Layer 1).
    draw_hill(
        x0,
        y0,
        w,
        h * 0.44,
        h * 0.14,
        srgb(0.42, 0.54, 0.63, 0.82),
        0.4,
    );
    // Mid calm sage hills (Layer 2).
    draw_hill(
        x0,
        y0,
        w,
        h * 0.31,
        h * 0.11,
        srgb(0.28, 0.43, 0.50, 0.92),
        1.7,
    );
    // Foreground deep pine hills (Layer 3).
    draw_hill(
        x0,
        y0,
        w,
        h * 0.19,
        h * 0.08,
        srgb(0.18, 0.30, 0.36, 1.0),
        3.1,
    );

    // Subtle distance cue dots drifting gently toward the sun.
    for i in 0..3 {
        let phase = (look_progress * 2.5 + i as f64 * 0.33) % 1.0;
        let dx = x0 + w * (0.37 + phase * 0.33);
        let dy = y0 + h * (0.44 + (phase * PI).sin() * 0.06);
        let alpha = (phase * PI).sin() * 0.42;
        srgb(1.0, 0.96, 0.85, alpha).setFill();
        draw_oval(dx, dy, 3.0, 3.0).fill();
    }

    // Pipo perched peacefully on the left side, gazing softly toward the distant sun!
    let breath = (time * 1.9).sin() * 0.025;
    let gaze_wave = 0.72 + (time * 0.7).sin() * 0.14;
    let pose = OwlPose {
        blink: owl_blink,
        gaze_x: gaze_wave,
        gaze_y: 0.16,
        wing_lift: (time * 1.2).sin().abs() * 0.08,
        breath,
        ear_perk: (time * 1.1).sin() * 0.15,
        tilt: -0.05 + (time * 0.8).sin() * 0.025,
        sparkle: if owl_blink > 0.7 { 0.85 } else { 0.25 },
        alpha: 1.0,
        show_branch: true,
        show_soft_halo: true,
        time,
    };
    draw_owl(x0 + w * 0.25, y0 + h * 0.42, 46.0, &pose);

    // Tiny subtle inner border highlight.
    srgb(1.0, 1.0, 1.0, 0.18).setStroke();
    clip.setLineWidth(1.5);
    clip.stroke();

    if let Some(ref c) = ctx {
        c.restoreGraphicsState();
    }
}

fn draw_cloud(cx: f64, cy: f64, scale: f64, alpha: f64) {
    srgb(1.0, 0.97, 0.93, alpha).setFill();
    draw_oval(cx, cy, 24.0 * scale, 10.5 * scale).fill();
    draw_oval(cx - 18.0 * scale, cy - 2.0 * scale, 15.0 * scale, 8.0 * scale).fill();
    draw_oval(cx + 18.0 * scale, cy - 2.5 * scale, 16.0 * scale, 7.5 * scale).fill();
    draw_oval(cx - 5.0 * scale, cy + 5.0 * scale, 13.0 * scale, 8.5 * scale).fill();
}

fn draw_hill(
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
        let y = y0 + base_h + (t * PI * 2.1 + phase).sin() * amp + (t * PI * 4.0).cos() * amp * 0.25;
        hill.lineToPoint(NSPoint::new(x, y));
    }
    hill.lineToPoint(NSPoint::new(x0 + w, y0));
    hill.closePath();
    color.setFill();
    hill.fill();
}

/// Draw a smooth circular progress ring with the countdown seconds centered inside.
pub fn draw_progress_ring(cx: f64, cy: f64, radius: f64, progress: f64, secs_left: u64) {
    let line_w = 5.5;
    let p = progress.clamp(0.0, 1.0);

    // Track ring.
    let track = NSBezierPath::bezierPath();
    track.appendBezierPathWithArcWithCenter_radius_startAngle_endAngle_clockwise(
        NSPoint::new(cx, cy),
        radius,
        0.0,
        360.0,
        false,
    );
    track.setLineWidth(line_w);
    srgb(1.0, 1.0, 1.0, 0.16).setStroke();
    track.stroke();

    // Active progress arc starting from 12 o'clock (90°), sweeping clockwise.
    if p > 0.005 {
        let start_deg = 90.0;
        let end_deg = 90.0 - p * 360.0;
        let arc = NSBezierPath::bezierPath();
        arc.appendBezierPathWithArcWithCenter_radius_startAngle_endAngle_clockwise(
            NSPoint::new(cx, cy),
            radius,
            start_deg,
            end_deg,
            true,
        );
        arc.setLineWidth(line_w);
        arc.setLineCapStyle(NSLineCapStyle::Round);
        srgb(0.96, 0.78, 0.46, 0.96).setStroke();
        arc.stroke();

        // Glowing leading dot on the progress arc tip.
        let rad = end_deg.to_radians();
        let dot_x = cx + radius * rad.cos();
        let dot_y = cy + radius * rad.sin();
        srgb(1.0, 0.92, 0.72, 0.95).setFill();
        draw_oval(dot_x, dot_y, 4.5, 4.5).fill();
    }

    // Countdown number.
    let label = NSString::from_str(&format!("{secs_left}"));
    let font = NSFont::monospacedDigitSystemFontOfSize_weight(22.0, unsafe { NSFontWeightSemibold });
    let color = srgb(1.0, 0.97, 0.92, 0.96);
    let attrs = NSDictionary::from_slices(
        unsafe { &[NSFontAttributeName, NSForegroundColorAttributeName] },
        &[font.as_ref(), color.as_ref()],
    );
    let size = unsafe { label.sizeWithAttributes(Some(&attrs)) };
    unsafe {
        label.drawAtPoint_withAttributes(
            NSPoint::new(cx - size.width / 2.0, cy - size.height / 2.0 + 4.0),
            Some(&attrs),
        );
    }

    let unit = NSString::from_str("sec");
    let ufont = NSFont::systemFontOfSize_weight(10.0, unsafe { NSFontWeightMedium });
    let ucolor = srgb(0.84, 0.90, 0.94, 0.75);
    let uattrs = NSDictionary::from_slices(
        unsafe { &[NSFontAttributeName, NSForegroundColorAttributeName] },
        &[ufont.as_ref(), ucolor.as_ref()],
    );
    let usize_ = unsafe { unit.sizeWithAttributes(Some(&uattrs)) };
    unsafe {
        unit.drawAtPoint_withAttributes(
            NSPoint::new(cx - usize_.width / 2.0, cy - radius * 0.62),
            Some(&uattrs),
        );
    }
}

/// Create a crisp template `NSImage` owl-head icon for the macOS menu bar (auto Light/Dark mode).
pub fn create_menu_bar_icon(paused: bool) -> Retained<NSImage> {
    let size = NSSize::new(18.0, 18.0);
    let image = NSImage::initWithSize(NSImage::alloc(), size);
    #[allow(deprecated)]
    image.lockFocus();

    let ink = srgb(0.0, 0.0, 0.0, if paused { 0.48 } else { 1.0 });
    ink.setStroke();
    ink.setFill();

    // Cute rounded owl silhouette.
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

    if paused {
        // Closed sleepy eyes when paused.
        for ex in [6.4_f64, 11.6_f64] {
            let e = NSBezierPath::bezierPath();
            e.moveToPoint(NSPoint::new(ex - 1.5, 9.2));
            e.curveToPoint_controlPoint1_controlPoint2(
                NSPoint::new(ex + 1.5, 9.2),
                NSPoint::new(ex - 0.5, 8.2),
                NSPoint::new(ex + 0.5, 8.2),
            );
            e.setLineWidth(1.3);
            e.setLineCapStyle(NSLineCapStyle::Round);
            e.stroke();
        }
    } else {
        // Bright open round owl eyes.
        draw_oval(6.4, 9.3, 1.55, 1.55).fill();
        draw_oval(11.6, 9.3, 1.55, 1.55).fill();
    }

    // Tiny triangle beak.
    let beak = NSBezierPath::bezierPath();
    beak.moveToPoint(NSPoint::new(8.0, 7.2));
    beak.lineToPoint(NSPoint::new(10.0, 7.2));
    beak.lineToPoint(NSPoint::new(9.0, 5.4));
    beak.closePath();
    beak.fill();

    #[allow(deprecated)]
    image.unlockFocus();
    image.setTemplate(true);
    image
}

/// Draw a subtle rounded card background for the Look-Away overlay.
pub fn draw_break_card_bg(bounds: NSRect) {
    let card = NSBezierPath::bezierPathWithRoundedRect_xRadius_yRadius(bounds, 28.0, 28.0);
    let top_col = srgb(0.11, 0.17, 0.22, 0.88);
    let bot_col = srgb(0.08, 0.13, 0.17, 0.92);
    if let Some(grad) =
        NSGradient::initWithStartingColor_endingColor(NSGradient::alloc(), &top_col, &bot_col)
    {
        grad.drawInBezierPath_angle(&card, -90.0);
    } else {
        top_col.setFill();
        card.fill();
    }
    srgb(1.0, 1.0, 1.0, 0.16).setStroke();
    card.setLineWidth(1.2);
    card.stroke();
}

/// Convenience helper for drawing centered text.
pub fn draw_centered_text(
    text: &str,
    center_x: CGFloat,
    y: CGFloat,
    font: &NSFont,
    color: &NSColor,
) {
    let s = NSString::from_str(text);
    let attrs = NSDictionary::from_slices(
        unsafe { &[NSFontAttributeName, NSForegroundColorAttributeName] },
        &[font.as_ref(), color.as_ref()],
    );
    let sz = unsafe { s.sizeWithAttributes(Some(&attrs)) };
    unsafe {
        s.drawAtPoint_withAttributes(NSPoint::new(center_x - sz.width / 2.0, y), Some(&attrs));
    }
}

/// Helper to create a `CGRect` (unused if not needed elsewhere, kept tidy).
#[allow(dead_code)]
pub fn cg_rect(x: f64, y: f64, w: f64, h: f64) -> CGRect {
    CGRect::new(CGPoint::new(x, y), CGSize::new(w, h))
}
