use objc2::sel;
use objc2_app_kit::{NSAlert, NSApplication, NSSound, NSWorkspace};
use objc2_core_graphics::{CGEventSource, CGEventSourceStateID, CGEventType};
use objc2_foundation::{MainThreadMarker, NSObjectProtocol, NSString, NSURL};

use crate::config::Config;

/// Queries macOS HID idle time (seconds since last keyboard/mouse/trackpad event).
pub(super) fn query_system_idle_secs() -> f64 {
    CGEventSource::seconds_since_last_event_type(
        CGEventSourceStateID::HIDSystemState,
        CGEventType(!0u32), // kCGAnyInputEventType
    )
}

pub(super) fn play_chime() {
    if let Some(sound) = NSSound::soundNamed(&NSString::from_str("Glass")) {
        sound.setVolume(0.35);
        sound.play();
    }
}

pub(super) fn show_research_stats(mtm: MainThreadMarker) {
    let app = NSApplication::sharedApplication(mtm);
    if app.respondsToSelector(sel!(activate)) {
        app.activate();
    } else {
        #[allow(deprecated)]
        app.activateIgnoringOtherApps(true);
    }
    let alert = NSAlert::new(mtm);
    alert.setMessageText(&NSString::from_str("Eye Health Science Behind LookAway"));
    alert.setInformativeText(&NSString::from_str(
        "• Normal relaxed blink rate: 15–20 blinks/min (every 3–4s).\n\
         • During screen focus: drops to 5–7 blinks/min (every 8–12s), with more incomplete blinks that accelerate tear evaporation.\n\
         • Clinical blink apps (e.g. WinkWell trials): use gentle 1.5s visual cues every 5s. Default here is 8s (balanced) with a 5s preset for dry eyes.\n\
         • 20-20-20 rule: every 20 min, look 20 ft away for 20s to relax ciliary focusing muscles & encourage full blinks.\n\
         • Ergonomics tip: keep your screen 15–20° below eye level to lower exposed eye surface and reduce incomplete blinks.\n\n\
         Idle Detection: if you step away for 2 minutes, the 20-minute timer resets automatically.",
    ));
    alert.addButtonWithTitle(&NSString::from_str("Got It"));
    alert.runModal();
}

pub(super) fn open_config_folder(config: &Config) {
    if let Some(dir) = Config::config_dir() {
        let _ = std::fs::create_dir_all(&dir);
        if let Some(cfg_path) = Config::config_path() {
            if !cfg_path.exists() {
                let _ = config.save();
            }
        }
        if let Some(url_str) = dir.to_str() {
            let ns_path = NSString::from_str(url_str);
            let url = NSURL::fileURLWithPath(&ns_path);
            NSWorkspace::sharedWorkspace().openURL(&url);
        }
    }
}
