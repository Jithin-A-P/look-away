use objc2::AnyThread;
use objc2_app_kit::{
    NSBezierPath, NSFont, NSFontAttributeName, NSFontWeightMedium, NSFontWeightSemibold,
    NSForegroundColorAttributeName, NSGradient, NSLineCapStyle, NSStringDrawing,
};
use objc2_foundation::{NSDictionary, NSPoint, NSRect, NSSize, NSString};

use crate::mascots::primitives::{draw_oval, srgb};
use crate::mascots::{break_theme, Mascot};

/// Draw the tiny "Blink" pill label below the avatar on the peek-in overlay.
pub(super) fn draw_blink_badge(mascot: Mascot, cx: f64, cy: f64, alpha: f64) {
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

/// Draw a subtle rounded card background tinted to match the active avatar.
pub(super) fn draw_break_card_bg(bounds: NSRect, mascot: Mascot) {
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

/// Draw a smooth circular progress ring with the countdown seconds centered inside.
pub(super) fn draw_progress_ring(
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
