pub mod blink;
mod chrome;
pub mod look_away;

use objc2::rc::Retained;
use objc2::runtime::AnyObject;
use objc2_app_kit::{
    NSBezelStyle, NSButton, NSColor, NSEvent, NSFont, NSFontWeightMedium, NSPanel, NSScreen,
    NSScreenSaverWindowLevel, NSWindowCollectionBehavior,
};
use objc2_foundation::{MainThreadMarker, NSRect, NSString};

pub use blink::{BlinkOverlay, BlinkViewData};
pub use look_away::{LookAwayOverlay, LookAwayViewData};

pub(super) fn configure_overlay_panel(panel: &NSPanel, click_through: bool) {
    panel.setOpaque(false);
    panel.setBackgroundColor(Some(&NSColor::clearColor()));
    panel.setHasShadow(false);
    panel.setLevel(NSScreenSaverWindowLevel);
    panel.setIgnoresMouseEvents(click_through);
    panel.setFloatingPanel(true);
    panel.setHidesOnDeactivate(false);
    panel.setBecomesKeyOnlyIfNeeded(true);
    panel.setCollectionBehavior(
        NSWindowCollectionBehavior::CanJoinAllSpaces
            | NSWindowCollectionBehavior::FullScreenAuxiliary
            | NSWindowCollectionBehavior::Stationary
            | NSWindowCollectionBehavior::IgnoresCycle,
    );
}

pub(super) fn make_card_button(
    mtm: MainThreadMarker,
    title: &str,
    frame: NSRect,
    target: &AnyObject,
    action: objc2::runtime::Sel,
) -> Retained<NSButton> {
    let title_ns = NSString::from_str(title);
    let btn =
        unsafe { NSButton::buttonWithTitle_target_action(&title_ns, Some(target), Some(action), mtm) };
    btn.setFrame(frame);
    btn.setBezelStyle(NSBezelStyle::Push);
    btn.setFont(Some(&NSFont::systemFontOfSize_weight(12.5, unsafe {
        NSFontWeightMedium
    })));
    btn
}

pub(super) fn active_screen_for_cursor(mtm: MainThreadMarker) -> Option<Retained<NSScreen>> {
    let mouse = NSEvent::mouseLocation();
    let screens = NSScreen::screens(mtm);
    for i in 0..screens.count() {
        let s = screens.objectAtIndex(i);
        let f = s.frame();
        if mouse.x >= f.origin.x
            && mouse.x <= f.origin.x + f.size.width
            && mouse.y >= f.origin.y
            && mouse.y <= f.origin.y + f.size.height
        {
            return Some(s);
        }
    }
    NSScreen::mainScreen(mtm)
}
