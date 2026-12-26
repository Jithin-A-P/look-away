mod app;
mod config;
mod mascots;
mod overlay;
mod state;

use objc2::runtime::ProtocolObject;
use objc2_app_kit::{NSApplication, NSApplicationActivationPolicy};
use objc2_foundation::MainThreadMarker;

use app::{AppDelegate, LaunchAction};
use config::Config;

fn print_help() {
    println!(
        "LookAway — Cute macOS background eye-care companion\n\
         \n\
         Avatars: Pipo the Owl, Momo the Cat, Boba the Frog, Mochi the Bunny, Miso the Dog\n\
         (switch anytime from the menu bar)\n\
         \n\
         USAGE:\n\
           look-away [OPTIONS]\n\
         \n\
         OPTIONS:\n\
           --preview-blink   Launch and immediately show the blink reminder overlay\n\
           --preview-break   Launch and immediately show the 20-20-20 look-away overlay\n\
           --stats           Print the clinical eye-health research behind the defaults\n\
           -h, --help        Show this help message\n"
    );
}

fn print_stats() {
    println!(
        "Research Stats Behind LookAway's Default Intervals\n\
         =================================================\n\
         • Normal relaxed blink rate:  15–20 blinks/min (every 3–4 seconds)\n\
         • Screen-focus blink rate:     5–7 blinks/min (every 8–12 seconds) + incomplete blinks\n\
         • Tear film break-up onset:    ~5–10 seconds without a complete blink\n\
         • Clinical trial (WinkWell):   gentle 1.5s visual cue every 5 seconds\n\
         • LookAway blink default:      every 8s (balanced) — presets: 5s, 8s, 10s, 15s, Off\n\
         • Look-away rule (20-20-20):   every 20 min, look 20 ft away for 20s\n\
         • Ergonomic gaze angle tip:    keep monitor 15–20° below eye level\n\
         • Idle reset:                  resets timers after 2 min away from input\n"
    );
}

fn main() {
    let mut launch_action = LaunchAction::Normal;
    for arg in std::env::args().skip(1) {
        match arg.as_str() {
            "--preview-blink" => launch_action = LaunchAction::PreviewBlink,
            "--preview-break" => launch_action = LaunchAction::PreviewBreak,
            "--stats" => {
                print_stats();
                return;
            }
            "-h" | "--help" => {
                print_help();
                return;
            }
            other => {
                eprintln!("Unknown option: {other}");
                print_help();
                std::process::exit(1);
            }
        }
    }

    let config = Config::load();

    // AppKit requires running on the main thread.
    let mtm = MainThreadMarker::new().expect("LookAway must run on the main thread");
    let app = NSApplication::sharedApplication(mtm);
    // Run as a pure background menu-bar accessory (no Dock icon clutter).
    app.setActivationPolicy(NSApplicationActivationPolicy::Accessory);

    let delegate = AppDelegate::new(mtm, config, launch_action);
    app.setDelegate(Some(ProtocolObject::from_ref(&*delegate)));
    app.run();
}
