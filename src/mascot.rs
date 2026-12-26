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

use crate::config::Mascot;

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
        Mascot::Owl => BreakTheme {
            backdrop: (0.05, 0.09, 0.14, 0.74),
            card_top: (0.10, 0.16, 0.22, 0.90),
            card_bot: (0.07, 0.12, 0.17, 0.94),
            accent_ring: (0.96, 0.78, 0.46, 0.96),
            accent_dot: (1.0, 0.92, 0.72, 0.95),
            pill_bg: (0.13, 0.20, 0.28, 0.86),
            heading: "Look 20 Feet Away",
        },
        Mascot::Cat => BreakTheme {
            backdrop: (0.11, 0.07, 0.10, 0.74),
            card_top: (0.19, 0.13, 0.16, 0.90),
            card_bot: (0.13, 0.09, 0.12, 0.94),
            accent_ring: (0.96, 0.66, 0.48, 0.96),
            accent_dot: (1.0, 0.85, 0.70, 0.95),
            pill_bg: (0.24, 0.15, 0.17, 0.86),
            heading: "Stretch Your Gaze",
        },
        Mascot::Frog => BreakTheme {
            backdrop: (0.04, 0.11, 0.10, 0.74),
            card_top: (0.08, 0.18, 0.16, 0.90),
            card_bot: (0.06, 0.13, 0.12, 0.94),
            accent_ring: (0.60, 0.86, 0.62, 0.96),
            accent_dot: (0.82, 0.96, 0.80, 0.95),
            pill_bg: (0.11, 0.22, 0.18, 0.86),
            heading: "Rest Your Eyes",
        },
        Mascot::Bunny => BreakTheme {
            backdrop: (0.10, 0.08, 0.13, 0.73),
            card_top: (0.17, 0.14, 0.21, 0.90),
            card_bot: (0.12, 0.10, 0.16, 0.94),
            accent_ring: (0.97, 0.72, 0.77, 0.96),
            accent_dot: (1.0, 0.88, 0.90, 0.95),
            pill_bg: (0.21, 0.16, 0.23, 0.86),
            heading: "Soften Your Focus",
        },
        Mascot::Dog => BreakTheme {
            backdrop: (0.05, 0.10, 0.12, 0.73),
            card_top: (0.11, 0.18, 0.19, 0.90),
            card_bot: (0.08, 0.13, 0.15, 0.94),
            accent_ring: (0.97, 0.80, 0.44, 0.96),
            accent_dot: (1.0, 0.93, 0.72, 0.95),
            pill_bg: (0.14, 0.21, 0.20, 0.86),
            heading: "Look Into the Distance",
        },
    }
}

struct EyeStyle {
    socket_color: Retained<NSColor>,
    lid_color: Retained<NSColor>,
    iris_top: Retained<NSColor>,
    iris_bot: Retained<NSColor>,
    ink_color: Retained<NSColor>,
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

fn draw_soft_halo(cx: f64, cy: f64, r: f64, edge_rgb: (f64, f64, f64), a: f64) {
    let halo_r = r * 1.48;
    let halo = draw_oval(cx, cy + r * 0.04, halo_r, halo_r * 0.96);
    let center_col = srgb(0.99, 0.97, 0.93, 0.28 * a);
    let edge_col = srgb(edge_rgb.0, edge_rgb.1, edge_rgb.2, 0.0);
    if let Some(grad) = NSGradient::initWithStartingColor_endingColor(
        NSGradient::alloc(),
        &center_col,
        &edge_col,
    ) {
        grad.drawInBezierPath_relativeCenterPosition(&halo, NSPoint::new(0.0, 0.0));
    }
}

fn draw_sparkles_if_active(pose: &MascotPose, a: f64) {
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
}

/// Draw the selected avatar centered at `(cx, cy)` with nominal body radius `r`.
pub fn draw_mascot(mascot: Mascot, cx: f64, cy: f64, r: f64, pose: &MascotPose) {
    if pose.alpha <= 0.005 {
        return;
    }
    match mascot {
        Mascot::Owl => draw_owl(cx, cy, r, pose),
        Mascot::Cat => draw_cat(cx, cy, r, pose),
        Mascot::Frog => draw_frog(cx, cy, r, pose),
        Mascot::Bunny => draw_bunny(cx, cy, r, pose),
        Mascot::Dog => draw_dog(cx, cy, r, pose),
    }
}

/// Draw Pipo the Owl centered at `(cx, cy)` with nominal body radius `r`.
fn draw_owl(cx: f64, cy: f64, r: f64, pose: &MascotPose) {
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
        srgb(1.0, 0.94, 0.78, 0.65 * a).setFill();
        draw_oval(bx - 0.022, by + 0.032, 0.032, 0.018).fill();

        // === Tucked honey-gold feet ===
        draw_foot(-0.27, -0.92, a);
        draw_foot(0.27, -0.92, a);

        draw_sparkles_if_active(pose, a);
    });
}

/// Draw Momo the Cat — cozy ginger tabby with pink inner ears, whiskers, and swaying tail.
fn draw_cat(cx: f64, cy: f64, r: f64, pose: &MascotPose) {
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
                wh.moveToPoint(NSPoint::new(face_shift_x + side * 0.50, 0.07 + face_shift_y + dy));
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

/// Draw Boba the Frog — plump matcha-sage frog with raised expressive eyes and lilypad perch.
fn draw_frog(cx: f64, cy: f64, r: f64, pose: &MascotPose) {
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

/// Draw Mochi the Bunny — soft cream-oat bunny with tall blush-lined ears and cotton tail.
fn draw_bunny(cx: f64, cy: f64, r: f64, pose: &MascotPose) {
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

/// Draw Miso the Dog — warm honey-caramel pup with floppy ears, cream muzzle, coral collar & wagging tail.
fn draw_dog(cx: f64, cy: f64, r: f64, pose: &MascotPose) {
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

#[allow(clippy::too_many_arguments)]
fn draw_mascot_eye(
    ex: f64,
    ey: f64,
    er: f64,
    gaze_x: f64,
    gaze_y: f64,
    blink: f64,
    side: f64,
    a: f64,
    style: &EyeStyle,
) {
    style.socket_color.setFill();
    draw_oval(ex, ey, er * 1.09, er * 1.09).fill();

    // When mostly closed (>= 0.80), draw a cute curved smiling blink arc.
    if blink >= 0.80 {
        style.lid_color.setFill();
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
        style.ink_color.setStroke();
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

    let ctx = NSGraphicsContext::currentContext();
    if let Some(ref c) = ctx {
        c.saveGraphicsState();
    }
    let eye_clip = draw_oval(ex, ey, er, er);
    eye_clip.addClip();

    // Warm sclera behind iris.
    srgb(0.99, 0.99, 1.0, a).setFill();
    eye_clip.fill();

    let iris_x = ex + gaze_x * er * 0.34;
    let iris_y = ey + gaze_y * er * 0.28;
    let iris_r = er * 0.86;

    let iris = draw_oval(iris_x, iris_y, iris_r, iris_r);
    if let Some(grad) = NSGradient::initWithStartingColor_endingColor(
        NSGradient::alloc(),
        &style.iris_top,
        &style.iris_bot,
    ) {
        grad.drawInBezierPath_angle(&iris, -90.0);
    } else {
        style.iris_top.setFill();
        iris.fill();
    }

    // Pupil center.
    srgb(0.08, 0.10, 0.14, a).setFill();
    draw_oval(iris_x, iris_y, iris_r * 0.56, iris_r * 0.56).fill();

    // Glossy specular highlights.
    srgb(1.0, 1.0, 1.0, 0.96 * a).setFill();
    draw_oval(
        iris_x - iris_r * 0.28,
        iris_y + iris_r * 0.30,
        iris_r * 0.26,
        iris_r * 0.22,
    )
    .fill();
    srgb(1.0, 1.0, 1.0, 0.82 * a).setFill();
    draw_oval(
        iris_x + iris_r * 0.28,
        iris_y - iris_r * 0.26,
        iris_r * 0.11,
        iris_r * 0.11,
    )
    .fill();

    // Animated upper & lower eyelids closing during blink.
    if blink > 0.01 {
        let cover = blink / 0.80;
        style.lid_color.setFill();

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

        style.ink_color.setStroke();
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

/// Draw the tiny "Blink" pill label below the avatar on the peek-in overlay.
pub fn draw_blink_badge(mascot: Mascot, cx: f64, cy: f64, alpha: f64) {
    if alpha <= 0.02 {
        return;
    }
    let theme = break_theme(mascot);
    let w = 68.0;
    let h = 21.0;
    let rect = NSRect::new(NSPoint::new(cx - w / 2.0, cy - h / 2.0), NSSize::new(w, h));
    let pill = NSBezierPath::bezierPathWithRoundedRect_xRadius_yRadius(rect, h / 2.0, h / 2.0);
    srgb(
        theme.pill_bg.0,
        theme.pill_bg.1,
        theme.pill_bg.2,
        theme.pill_bg.3 * alpha,
    )
    .setFill();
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
        Mascot::Owl => draw_owl_scene(rect, time, mascot_blink, look_progress),
        Mascot::Cat => draw_cat_scene(rect, time, mascot_blink, look_progress),
        Mascot::Frog => draw_frog_scene(rect, time, mascot_blink, look_progress),
        Mascot::Bunny => draw_bunny_scene(rect, time, mascot_blink, look_progress),
        Mascot::Dog => draw_dog_scene(rect, time, mascot_blink, look_progress),
    }

    // Subtle inner border highlight.
    srgb(1.0, 1.0, 1.0, 0.18).setStroke();
    clip.setLineWidth(1.5);
    clip.stroke();

    if let Some(ref c) = ctx {
        c.restoreGraphicsState();
    }
}

fn draw_sky_gradient(rect: NSRect, top: Retained<NSColor>, bot: Retained<NSColor>) {
    if let Some(grad) =
        NSGradient::initWithStartingColor_endingColor(NSGradient::alloc(), &top, &bot)
    {
        grad.drawInRect_angle(rect, -90.0);
    } else {
        top.setFill();
        NSBezierPath::fillRect(rect);
    }
}

fn draw_sun_glow(cx: f64, cy: f64, glow_r: f64, disc_r: f64, glow_col: Retained<NSColor>, disc_col: Retained<NSColor>) {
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

fn draw_drifting_dots(x0: f64, y0: f64, w: f64, h: f64, look_progress: f64, color_rgb: (f64, f64, f64)) {
    for i in 0..3 {
        let phase = (look_progress * 2.5 + i as f64 * 0.33) % 1.0;
        let dx = x0 + w * (0.37 + phase * 0.34);
        let dy = y0 + h * (0.44 + (phase * PI).sin() * 0.06);
        let alpha = (phase * PI).sin() * 0.44;
        srgb(color_rgb.0, color_rgb.1, color_rgb.2, alpha).setFill();
        draw_oval(dx, dy, 3.0, 3.0).fill();
    }
}

fn make_scene_pose(time: f64, mascot_blink: f64) -> MascotPose {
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

/// Pipo the Owl — twilight pine hills, twinkling stars, and a cozy wooden branch.
fn draw_owl_scene(rect: NSRect, time: f64, mascot_blink: f64, look_progress: f64) {
    let (x0, y0, w, h) = (rect.origin.x, rect.origin.y, rect.size.width, rect.size.height);
    draw_sky_gradient(rect, srgb(0.16, 0.26, 0.38, 1.0), srgb(0.88, 0.75, 0.66, 1.0));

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

    draw_hill(x0, y0, w, h * 0.42, h * 0.13, srgb(0.36, 0.48, 0.59, 0.84), 0.4);
    draw_hill(x0, y0, w, h * 0.28, h * 0.10, srgb(0.24, 0.38, 0.47, 0.92), 1.8);

    // Distant pine tree silhouettes along the mid ridge.
    srgb(0.18, 0.29, 0.38, 0.92).setFill();
    for &(px, py, ph) in &[(0.58, 0.27, 26.0), (0.63, 0.25, 34.0), (0.69, 0.26, 23.0), (0.88, 0.28, 30.0), (0.93, 0.26, 22.0)] {
        let tx = x0 + w * px;
        let ty = y0 + h * py;
        let pine = NSBezierPath::bezierPath();
        pine.moveToPoint(NSPoint::new(tx, ty + ph));
        pine.lineToPoint(NSPoint::new(tx + ph * 0.34, ty));
        pine.lineToPoint(NSPoint::new(tx - ph * 0.34, ty));
        pine.closePath();
        pine.fill();
    }

    draw_hill(x0, y0, w, h * 0.16, h * 0.06, srgb(0.14, 0.24, 0.31, 1.0), 3.1);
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
    draw_owl(x0 + w * 0.24, y0 + h * 0.44, 46.0, &pose);
}

/// Momo the Cat — cozy golden-hour window sill with plush cushion, warm teacup & sunset rooftops.
fn draw_cat_scene(rect: NSRect, time: f64, mascot_blink: f64, look_progress: f64) {
    let (x0, y0, w, h) = (rect.origin.x, rect.origin.y, rect.size.width, rect.size.height);
    draw_sky_gradient(rect, srgb(0.38, 0.24, 0.38, 1.0), srgb(0.99, 0.74, 0.54, 1.0));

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
    for &(sx, sy, sr, phase) in &[(0.18, 0.86, 2.5, 0.4), (0.42, 0.89, 2.2, 1.9), (0.64, 0.84, 2.8, 3.1)] {
        let tw = 0.45 + 0.55 * (time * 1.6 + phase).sin();
        draw_sparkle(x0 + w * sx, y0 + h * sy, sr * tw, srgb(1.0, 0.95, 0.88, 0.72 * tw));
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
        (0.46, 0.30), (0.50, 0.30), (0.48, 0.24),
        (0.59, 0.35), (0.62, 0.29),
        (0.83, 0.40), (0.83, 0.33), (0.93, 0.36), (0.93, 0.27),
    ] {
        NSBezierPath::fillRect(NSRect::new(
            NSPoint::new(x0 + w * wx, y0 + h * wy),
            NSSize::new(7.0, 9.0),
        ));
    }

    draw_drifting_dots(x0, y0, w, h, look_progress, (1.0, 0.90, 0.74));

    // Cozy warm wooden window sill ledge running across the foreground.
    let sill_rect = NSRect::new(NSPoint::new(x0, y0), NSSize::new(w, sill_h));
    draw_sky_gradient(sill_rect, srgb(0.46, 0.30, 0.22, 1.0), srgb(0.29, 0.18, 0.14, 1.0));
    srgb(0.76, 0.56, 0.42, 0.55).setFill();
    NSBezierPath::fillRect(NSRect::new(
        NSPoint::new(x0, y0 + sill_h - 3.5),
        NSSize::new(w, 3.5),
    ));

    // Subtle dark wood window pane side pillars.
    srgb(0.22, 0.14, 0.13, 0.92).setFill();
    NSBezierPath::fillRect(NSRect::new(NSPoint::new(x0, y0 + sill_h), NSSize::new(14.0, h - sill_h)));
    NSBezierPath::fillRect(NSRect::new(NSPoint::new(x0 + w - 14.0, y0 + sill_h), NSSize::new(14.0, h - sill_h)));

    // Cozy steaming ceramic teacup sitting on the right side of the sill.
    let cup_x = x0 + w * 0.80;
    let cup_y = y0 + sill_h;
    srgb(0.95, 0.91, 0.86, 0.96).setFill();
    let cup = NSBezierPath::bezierPathWithRoundedRect_xRadius_yRadius(
        NSRect::new(NSPoint::new(cup_x - 14.0, cup_y - 2.0), NSSize::new(28.0, 22.0)),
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
    draw_cat(x0 + w * 0.28, y0 + sill_h + 46.0, 44.0, &pose);
}

/// Boba the Frog — tranquil misty dawn lotus pond with shimmering ripples & blooming lotus.
fn draw_frog_scene(rect: NSRect, time: f64, mascot_blink: f64, look_progress: f64) {
    let (x0, y0, w, h) = (rect.origin.x, rect.origin.y, rect.size.width, rect.size.height);
    draw_sky_gradient(rect, srgb(0.18, 0.40, 0.42, 1.0), srgb(0.95, 0.87, 0.78, 1.0));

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
    draw_hill(x0, y0 + water_h - 4.0, w, h * 0.14, h * 0.06, srgb(0.24, 0.42, 0.39, 0.78), 1.1);
    draw_hill(x0, y0 + water_h - 4.0, w, h * 0.07, h * 0.03, srgb(0.17, 0.32, 0.29, 0.92), 2.6);

    // Calm shimmering pond water.
    let water_rect = NSRect::new(NSPoint::new(x0, y0), NSSize::new(w, water_h));
    draw_sky_gradient(water_rect, srgb(0.18, 0.40, 0.40, 1.0), srgb(0.08, 0.22, 0.23, 1.0));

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
        draw_oval(base_x + lean * 34.0 + sway, y0 + water_h + rh - 18.0, 3.8, 9.0).fill();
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
        draw_oval(x0 + w * fx, y0 + h * fy + (time * 1.5 + phase).sin() * 3.0, 2.4, 2.4).fill();
    }

    // Boba resting calmly on his floating lilypad (NO branch!).
    let mut pose = make_scene_pose(time, mascot_blink);
    pose.show_perch = true;
    draw_frog(x0 + w * 0.26, y0 + water_h * 0.52 + 44.0, 45.0, &pose);
}

/// Mochi the Bunny — pastel spring meadow hills dotted with daisies & drifting dandelion puffs.
fn draw_bunny_scene(rect: NSRect, time: f64, mascot_blink: f64, look_progress: f64) {
    let (x0, y0, w, h) = (rect.origin.x, rect.origin.y, rect.size.width, rect.size.height);
    draw_sky_gradient(rect, srgb(0.45, 0.58, 0.78, 1.0), srgb(0.99, 0.87, 0.86, 1.0));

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
    draw_hill(x0, y0, w, h * 0.42, h * 0.12, srgb(0.62, 0.79, 0.62, 0.90), 0.7);
    draw_hill(x0, y0, w, h * 0.30, h * 0.10, srgb(0.48, 0.69, 0.49, 0.95), 2.1);
    draw_hill(x0, y0, w, h * 0.18, h * 0.06, srgb(0.36, 0.58, 0.39, 1.0), 3.4);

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
    draw_bunny(x0 + w * 0.25, y0 + h * 0.41, 41.0, &pose);
}

/// Miso the Dog — sunny late-afternoon park hill, wooden fence, distant oak trees & picnic mat.
fn draw_dog_scene(rect: NSRect, time: f64, mascot_blink: f64, look_progress: f64) {
    let (x0, y0, w, h) = (rect.origin.x, rect.origin.y, rect.size.width, rect.size.height);
    draw_sky_gradient(rect, srgb(0.32, 0.56, 0.72, 1.0), srgb(0.99, 0.87, 0.66, 1.0));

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
    draw_hill(x0, y0, w, h * 0.42, h * 0.11, srgb(0.50, 0.68, 0.45, 0.88), 0.3);

    // Rounded distant park oak trees on the right ridge.
    for &(tx, ty, tr) in &[(0.60, 0.44, 18.0), (0.65, 0.42, 24.0), (0.87, 0.45, 22.0), (0.93, 0.42, 17.0)] {
        let cx = x0 + w * tx;
        let cy = y0 + h * ty;
        srgb(0.36, 0.26, 0.19, 0.85).setFill();
        NSBezierPath::fillRect(NSRect::new(NSPoint::new(cx - 2.5, cy - 18.0), NSSize::new(5.0, 18.0)));
        srgb(0.33, 0.54, 0.34, 0.95).setFill();
        draw_oval(cx, cy + 2.0, tr, tr * 0.82).fill();
        srgb(0.45, 0.67, 0.41, 0.75).setFill();
        draw_oval(cx + tr * 0.2, cy + tr * 0.2, tr * 0.55, tr * 0.45).fill();
    }

    draw_hill(x0, y0, w, h * 0.30, h * 0.08, srgb(0.38, 0.59, 0.37, 0.96), 1.9);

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

    draw_hill(x0, y0, w, h * 0.17, h * 0.05, srgb(0.28, 0.48, 0.31, 1.0), 3.3);
    draw_drifting_dots(x0, y0, w, h, look_progress, (1.0, 0.94, 0.74));

    let mut pose = make_scene_pose(time, mascot_blink);
    pose.show_perch = true;
    draw_dog(x0 + w * 0.25, y0 + h * 0.42, 44.0, &pose);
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
pub fn draw_progress_ring(
    mascot: Mascot,
    cx: f64,
    cy: f64,
    radius: f64,
    progress: f64,
    secs_left: u64,
) {
    let theme = break_theme(mascot);
    let line_w = 5.5;
    let p = progress.clamp(0.0, 1.0);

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
        srgb(
            theme.accent_ring.0,
            theme.accent_ring.1,
            theme.accent_ring.2,
            theme.accent_ring.3,
        )
        .setStroke();
        arc.stroke();

        let rad = end_deg.to_radians();
        let dot_x = cx + radius * rad.cos();
        let dot_y = cy + radius * rad.sin();
        srgb(
            theme.accent_dot.0,
            theme.accent_dot.1,
            theme.accent_dot.2,
            theme.accent_dot.3,
        )
        .setFill();
        draw_oval(dot_x, dot_y, 4.5, 4.5).fill();
    }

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

fn draw_menu_bar_eyes(lx: f64, rx: f64, y: f64, eye_r: f64, paused: bool) {
    if paused {
        for ex in [lx, rx] {
            let e = NSBezierPath::bezierPath();
            e.moveToPoint(NSPoint::new(ex - 1.5, y));
            e.curveToPoint_controlPoint1_controlPoint2(
                NSPoint::new(ex + 1.5, y),
                NSPoint::new(ex - 0.5, y - 1.0),
                NSPoint::new(ex + 0.5, y - 1.0),
            );
            e.setLineWidth(1.3);
            e.setLineCapStyle(NSLineCapStyle::Round);
            e.stroke();
        }
    } else {
        draw_oval(lx, y, eye_r, eye_r).fill();
        draw_oval(rx, y, eye_r, eye_r).fill();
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
        Mascot::Owl => {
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
        Mascot::Cat => {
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
        Mascot::Frog => {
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
        Mascot::Bunny => {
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
        Mascot::Dog => {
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
    }

    #[allow(deprecated)]
    image.unlockFocus();
    image.setTemplate(true);
    image
}

/// Draw a subtle rounded card background tinted to match the active avatar.
pub fn draw_break_card_bg(bounds: NSRect, mascot: Mascot) {
    let theme = break_theme(mascot);
    let card = NSBezierPath::bezierPathWithRoundedRect_xRadius_yRadius(bounds, 28.0, 28.0);
    let top_col = srgb(
        theme.card_top.0,
        theme.card_top.1,
        theme.card_top.2,
        theme.card_top.3,
    );
    let bot_col = srgb(
        theme.card_bot.0,
        theme.card_bot.1,
        theme.card_bot.2,
        theme.card_bot.3,
    );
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
