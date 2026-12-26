use objc2::rc::Retained;
use objc2::AnyThread;
use objc2_app_kit::{
    NSBezierPath, NSColor, NSFont, NSFontAttributeName, NSForegroundColorAttributeName, NSGradient,
    NSGraphicsContext, NSLineCapStyle, NSStringDrawing,
};
use objc2_core_foundation::CGFloat;
use objc2_core_graphics::CGContext;
use objc2_foundation::{NSDictionary, NSPoint, NSRect, NSSize, NSString};

use super::MascotPose;

pub(super) struct EyeStyle {
    pub socket_color: Retained<NSColor>,
    pub lid_color: Retained<NSColor>,
    pub iris_top: Retained<NSColor>,
    pub iris_bot: Retained<NSColor>,
    pub ink_color: Retained<NSColor>,
}

pub(crate) fn srgb(r: f64, g: f64, b: f64, a: f64) -> Retained<NSColor> {
    NSColor::colorWithSRGBRed_green_blue_alpha(r, g, b, a)
}

pub(super) fn with_ctx_transform<F: FnOnce()>(
    tx: f64,
    ty: f64,
    angle: f64,
    sx: f64,
    sy: f64,
    f: F,
) {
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

pub(crate) fn draw_oval(cx: f64, cy: f64, rx: f64, ry: f64) -> Retained<NSBezierPath> {
    NSBezierPath::bezierPathWithOvalInRect(NSRect::new(
        NSPoint::new(cx - rx, cy - ry),
        NSSize::new(rx * 2.0, ry * 2.0),
    ))
}

pub(super) fn draw_soft_halo(cx: f64, cy: f64, r: f64, edge_rgb: (f64, f64, f64), a: f64) {
    let halo_r = r * 1.48;
    let halo = draw_oval(cx, cy + r * 0.04, halo_r, halo_r * 0.96);
    let center_col = srgb(0.99, 0.97, 0.93, 0.28 * a);
    let edge_col = srgb(edge_rgb.0, edge_rgb.1, edge_rgb.2, 0.0);
    if let Some(grad) =
        NSGradient::initWithStartingColor_endingColor(NSGradient::alloc(), &center_col, &edge_col)
    {
        grad.drawInBezierPath_relativeCenterPosition(&halo, NSPoint::new(0.0, 0.0));
    }
}

pub(super) fn draw_sparkles_if_active(pose: &MascotPose, a: f64) {
    if pose.sparkle > 0.02 {
        let s = pose.sparkle.clamp(0.0, 1.0);
        let pulse = 0.8 + 0.2 * (pose.time * 6.0).sin();
        draw_sparkle(
            0.92,
            0.68,
            0.14 * s * pulse,
            srgb(1.0, 0.92, 0.58, 0.92 * s * a),
        );
        draw_sparkle(
            -0.96,
            0.42,
            0.10 * s * (1.1 - 0.2 * pulse),
            srgb(0.75, 0.93, 0.98, 0.88 * s * a),
        );
        draw_sparkle(
            0.72,
            0.96,
            0.08 * s * pulse,
            srgb(1.0, 0.82, 0.78, 0.85 * s * a),
        );
    }
}

#[allow(clippy::too_many_arguments)]
pub(super) fn draw_mascot_eye(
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
            l.lineToPoint(NSPoint::new(
                lx + side * 0.058,
                ly - 0.042 - lash as f64 * 0.015,
            ));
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

pub(super) fn draw_sparkle(cx: f64, cy: f64, size: f64, color: Retained<NSColor>) {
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

pub(super) fn draw_menu_bar_eyes(lx: f64, rx: f64, y: f64, eye_r: f64, paused: bool) {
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

/// Convenience helper for drawing centered text.
pub(crate) fn draw_centered_text(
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
