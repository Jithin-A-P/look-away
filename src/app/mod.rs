mod menu;
mod platform;

use std::cell::RefCell;
use std::time::{Duration, Instant};

use objc2::rc::Retained;
use objc2::runtime::AnyObject;
use objc2::{define_class, msg_send, sel, DefinedClass, MainThreadOnly};
use objc2_app_kit::{NSApplication, NSApplicationDelegate, NSMenuItem, NSStatusItem};
use objc2_foundation::{MainThreadMarker, NSNotification, NSObject, NSObjectProtocol, NSTimer};

use crate::config::{BlinkPosition, BlinkStyle, Config};
use crate::mascots::{Mascot, MascotPose};
use crate::overlay::look_away::TIPS;
use crate::overlay::{BlinkOverlay, BlinkViewData, LookAwayOverlay, LookAwayViewData};
use crate::state::{
    blink_peek_pose, ease_out_cubic, perched_blink_amount, SchedulerState, BLINK_PEEK_DURATION,
    BLINK_PERCHED_PULSE_DURATION,
};

#[derive(Debug, Clone, Copy)]
pub enum LaunchAction {
    Normal,
    PreviewBlink,
    PreviewBreak,
}

pub struct AppDelegateIvars {
    pub(super) state: RefCell<SchedulerState>,
    pub(super) status_item: RefCell<Option<Retained<NSStatusItem>>>,
    pub(super) status_label_item: RefCell<Option<Retained<NSMenuItem>>>,
    pub(super) pause_item: RefCell<Option<Retained<NSMenuItem>>>,
    blink_overlay: RefCell<Option<BlinkOverlay>>,
    look_away_overlay: RefCell<Option<LookAwayOverlay>>,
    timer: RefCell<Option<Retained<NSTimer>>>,
    launch_action: LaunchAction,
}

define_class!(
    #[unsafe(super(NSObject))]
    #[thread_kind = MainThreadOnly]
    #[name = "LookAwayAppDelegate"]
    #[ivars = AppDelegateIvars]
    pub struct AppDelegate;

    unsafe impl NSObjectProtocol for AppDelegate {}

    unsafe impl NSApplicationDelegate for AppDelegate {
        #[unsafe(method(applicationDidFinishLaunching:))]
        fn did_finish_launching(&self, _notification: &NSNotification) {
            let mtm = self.mtm();
            self.setup_status_bar(mtm);
            *self.ivars().blink_overlay.borrow_mut() = Some(BlinkOverlay::new(mtm));
            *self.ivars().look_away_overlay.borrow_mut() = Some(LookAwayOverlay::new(mtm));

            // Respect initial perched mode if enabled in config (unless immediately previewing a break).
            if !matches!(self.ivars().launch_action, LaunchAction::PreviewBreak) {
                let s = self.ivars().state.borrow();
                if s.config.blink_style == BlinkStyle::Perched && s.config.blink_interval_secs > 0 {
                    if let Some(ov) = self.ivars().blink_overlay.borrow().as_ref() {
                        ov.show(
                            s.config.blink_position,
                            BlinkViewData {
                                mascot: s.config.mascot,
                                pose: MascotPose {
                                    alpha: s.config.blink_opacity * 0.85,
                                    show_perch: true,
                                    show_soft_halo: true,
                                    ..MascotPose::default()
                                },
                                ..BlinkViewData::default()
                            },
                        );
                    }
                }
            }

            self.start_timer();

            match self.ivars().launch_action {
                LaunchAction::Normal => {
                    // Greet the user with a gentle first blink so they immediately see their avatar working!
                    let now = Instant::now();
                    self.ivars().state.borrow_mut().trigger_blink(now);
                }
                LaunchAction::PreviewBlink => {
                    let now = Instant::now();
                    self.ivars().state.borrow_mut().trigger_blink(now);
                }
                LaunchAction::PreviewBreak => {
                    let now = Instant::now();
                    self.ivars().state.borrow_mut().trigger_look_away(now);
                    self.show_look_away_overlay(now);
                }
            }
        }

        #[unsafe(method(applicationWillTerminate:))]
        fn will_terminate(&self, _notification: &NSNotification) {
            if let Some(t) = self.ivars().timer.borrow_mut().take() {
                t.invalidate();
            }
        }
    }

    impl AppDelegate {
        #[unsafe(method(tick:))]
        fn on_tick(&self, _timer: &NSTimer) {
            self.handle_tick();
        }

        #[unsafe(method(togglePause:))]
        fn on_toggle_pause(&self, _sender: &AnyObject) {
            let paused = {
                let mut s = self.ivars().state.borrow_mut();
                s.toggle_pause();
                s.paused
            };
            if paused {
                self.hide_all_overlays();
            }
            self.refresh_menu_state();
        }

        #[unsafe(method(pause30Min:))]
        fn on_pause_30(&self, _sender: &AnyObject) {
            self.ivars()
                .state
                .borrow_mut()
                .pause_for(Duration::from_secs(30 * 60), Instant::now());
            self.hide_all_overlays();
            self.refresh_menu_state();
        }

        #[unsafe(method(pause1Hour:))]
        fn on_pause_60(&self, _sender: &AnyObject) {
            self.ivars()
                .state
                .borrow_mut()
                .pause_for(Duration::from_secs(60 * 60), Instant::now());
            self.hide_all_overlays();
            self.refresh_menu_state();
        }

        #[unsafe(method(previewBlink:))]
        fn on_preview_blink(&self, _sender: &AnyObject) {
            let now = Instant::now();
            self.ivars().state.borrow_mut().trigger_blink(now);
        }

        #[unsafe(method(previewBreak:))]
        fn on_preview_break(&self, _sender: &AnyObject) {
            let now = Instant::now();
            self.ivars().state.borrow_mut().trigger_look_away(now);
            self.play_chime();
            self.show_look_away_overlay(now);
        }

        #[unsafe(method(skipBreak:))]
        fn on_skip_break(&self, _sender: &AnyObject) {
            self.ivars().state.borrow_mut().skip_look_away();
            if let Some(ov) = self.ivars().look_away_overlay.borrow().as_ref() {
                ov.hide();
            }
            self.refresh_menu_state();
        }

        #[unsafe(method(snoozeBreak:))]
        fn on_snooze_break(&self, _sender: &AnyObject) {
            self.ivars().state.borrow_mut().snooze_look_away(5 * 60);
            if let Some(ov) = self.ivars().look_away_overlay.borrow().as_ref() {
                ov.hide();
            }
            self.refresh_menu_state();
        }

        #[unsafe(method(setMascot:))]
        fn on_set_mascot(&self, sender: &NSMenuItem) {
            let all = Mascot::all();
            let idx = (sender.tag().max(0) as usize).min(all.len() - 1);
            let selected = all[idx];
            {
                let mut s = self.ivars().state.borrow_mut();
                s.config.mascot = selected;
                let _ = s.config.save();
                if !s.look_away_active && !s.is_paused(Instant::now()) {
                    s.trigger_blink(Instant::now());
                }
            }
            self.rebuild_menu();
        }

        #[unsafe(method(setBlinkInterval:))]
        fn on_set_blink_interval(&self, sender: &NSMenuItem) {
            let tag = sender.tag().max(0) as u64;
            {
                let mut s = self.ivars().state.borrow_mut();
                s.config.blink_interval_secs = tag;
                s.blink_elapsed_secs = 0.0;
                let _ = s.config.save();
                if tag == 0 {
                    s.blink_active = false;
                    s.blink_started_at = None;
                    if let Some(ov) = self.ivars().blink_overlay.borrow().as_ref() {
                        ov.hide();
                    }
                }
            }
            self.rebuild_menu();
        }

        #[unsafe(method(setBlinkStyle:))]
        fn on_set_blink_style(&self, sender: &NSMenuItem) {
            let style = if sender.tag() == 1 {
                BlinkStyle::Perched
            } else {
                BlinkStyle::PeekAndFade
            };
            {
                let mut s = self.ivars().state.borrow_mut();
                s.config.blink_style = style;
                let _ = s.config.save();
                if style == BlinkStyle::PeekAndFade && !s.blink_active {
                    if let Some(ov) = self.ivars().blink_overlay.borrow().as_ref() {
                        ov.hide();
                    }
                } else if style == BlinkStyle::Perched
                    && s.config.blink_interval_secs > 0
                    && !s.look_away_active
                    && !s.is_paused(Instant::now())
                {
                    if let Some(ov) = self.ivars().blink_overlay.borrow().as_ref() {
                        ov.sync_perched_visibility(
                            style,
                            false,
                            s.config.blink_position,
                            BlinkViewData {
                                mascot: s.config.mascot,
                                pose: MascotPose {
                                    alpha: s.config.blink_opacity * 0.76,
                                    show_perch: true,
                                    show_soft_halo: true,
                                    time: s.total_time,
                                    ..MascotPose::default()
                                },
                                ..BlinkViewData::default()
                            },
                        );
                    }
                }
            }
            self.rebuild_menu();
        }

        #[unsafe(method(setBlinkPosition:))]
        fn on_set_blink_position(&self, sender: &NSMenuItem) {
            let all = BlinkPosition::all();
            let idx = (sender.tag().max(0) as usize).min(all.len() - 1);
            {
                let mut s = self.ivars().state.borrow_mut();
                s.config.blink_position = all[idx];
                let _ = s.config.save();
                if let Some(ov) = self.ivars().blink_overlay.borrow().as_ref() {
                    ov.reposition(all[idx]);
                }
                s.trigger_blink(Instant::now());
            }
            self.rebuild_menu();
        }

        #[unsafe(method(setLookAwayInterval:))]
        fn on_set_look_away_interval(&self, sender: &NSMenuItem) {
            let tag = sender.tag().max(0) as u64;
            {
                let mut s = self.ivars().state.borrow_mut();
                s.config.look_away_interval_secs = tag;
                s.look_away_elapsed_secs = 0.0;
                let _ = s.config.save();
            }
            self.rebuild_menu();
        }

        #[unsafe(method(setLookAwayDuration:))]
        fn on_set_look_away_duration(&self, sender: &NSMenuItem) {
            let tag = sender.tag().max(5) as u64;
            {
                let mut s = self.ivars().state.borrow_mut();
                s.config.look_away_duration_secs = tag;
                let _ = s.config.save();
            }
            self.rebuild_menu();
        }

        #[unsafe(method(toggleSound:))]
        fn on_toggle_sound(&self, _sender: &AnyObject) {
            let enabled = {
                let mut s = self.ivars().state.borrow_mut();
                s.config.sound_enabled = !s.config.sound_enabled;
                let _ = s.config.save();
                s.config.sound_enabled
            };
            if enabled {
                self.play_chime();
            }
            self.rebuild_menu();
        }

        #[unsafe(method(showResearchStats:))]
        fn on_show_research_stats(&self, _sender: &AnyObject) {
            platform::show_research_stats(self.mtm());
        }

        #[unsafe(method(openConfigFolder:))]
        fn on_open_config_folder(&self, _sender: &AnyObject) {
            let cfg = self.ivars().state.borrow().config.clone();
            platform::open_config_folder(&cfg);
        }

        #[unsafe(method(quitApp:))]
        fn on_quit(&self, _sender: &AnyObject) {
            let app = NSApplication::sharedApplication(self.mtm());
            app.terminate(None);
        }
    }
);

impl AppDelegate {
    pub fn new(mtm: MainThreadMarker, config: Config, launch_action: LaunchAction) -> Retained<Self> {
        let now = Instant::now();
        let this = Self::alloc(mtm).set_ivars(AppDelegateIvars {
            state: RefCell::new(SchedulerState::new(config, now)),
            status_item: RefCell::new(None),
            status_label_item: RefCell::new(None),
            pause_item: RefCell::new(None),
            blink_overlay: RefCell::new(None),
            look_away_overlay: RefCell::new(None),
            timer: RefCell::new(None),
            launch_action,
        });
        unsafe { msg_send![super(this), init] }
    }

    fn start_timer(&self) {
        // 30 FPS tick gives buttery-smooth avatar blinks, cloud drifts, and progress ring sweeps
        // while keeping background CPU usage tiny (~<0.3%).
        let target_obj: &AnyObject = self.as_ref();
        let timer = unsafe {
            NSTimer::scheduledTimerWithTimeInterval_target_selector_userInfo_repeats(
                1.0 / 30.0,
                target_obj,
                sel!(tick:),
                None,
                true,
            )
        };
        *self.ivars().timer.borrow_mut() = Some(timer);
    }

    fn handle_tick(&self) {
        let now = Instant::now();
        let idle_secs = platform::query_system_idle_secs();

        let (
            events,
            mascot,
            style,
            opacity,
            position,
            paused,
            total_time,
            blink_active,
            blink_progress,
            look_away_active,
            break_progress,
            secs_left,
            breaks_completed,
        ) = {
            let mut s = self.ivars().state.borrow_mut();
            let anim_dur = match s.config.blink_style {
                BlinkStyle::PeekAndFade => BLINK_PEEK_DURATION,
                BlinkStyle::Perched => BLINK_PERCHED_PULSE_DURATION,
            };
            let ev = s.tick(now, idle_secs, anim_dur);
            let mascot = s.config.mascot;
            let style = s.config.blink_style;
            let opacity = s.config.blink_opacity;
            let position = s.config.blink_position;
            let paused = s.is_paused(now);
            let total_time = s.total_time;
            let blink_active = s.blink_active;
            let blink_progress = s.blink_progress(now, anim_dur);
            let look_away_active = s.look_away_active;
            let break_progress = s.break_progress(now);
            let secs_left = s.break_remaining_secs(now).ceil() as u64;
            let breaks_completed = s.breaks_completed;
            (
                ev,
                mascot,
                style,
                opacity,
                position,
                paused,
                total_time,
                blink_active,
                blink_progress,
                look_away_active,
                break_progress,
                secs_left,
                breaks_completed,
            )
        };

        // Handle Look-Away start/end transitions.
        if events.start_look_away {
            if let Some(ov) = self.ivars().blink_overlay.borrow().as_ref() {
                ov.hide();
            }
            self.play_chime();
            self.show_look_away_overlay(now);
        } else if events.end_look_away {
            self.play_chime();
            if let Some(ov) = self.ivars().look_away_overlay.borrow().as_ref() {
                ov.hide();
            }
        }

        // Update active Look-Away animation frame.
        if look_away_active {
            if let Some(ov) = self.ivars().look_away_overlay.borrow().as_ref() {
                let fade = ease_out_cubic((break_progress / 0.05).min(1.0))
                    * ease_out_cubic(((1.0 - break_progress) / 0.04).min(1.0));
                // Slow calming blinks every ~4 seconds while the avatar watches the horizon.
                let cycle = total_time % 4.2;
                let mascot_blink = if cycle > 3.55 {
                    perched_blink_amount((cycle - 3.55) / 0.65)
                } else {
                    0.0
                };
                let tip_index = (breaks_completed as usize) % TIPS.len();
                ov.update(&LookAwayViewData {
                    mascot,
                    progress: break_progress,
                    secs_left,
                    time: total_time,
                    mascot_blink,
                    fade_alpha: fade,
                    tip_index,
                    is_primary: true,
                });
            }
        } else if blink_active || (style == BlinkStyle::Perched && !paused) {
            if let Some(ov) = self.ivars().blink_overlay.borrow().as_ref() {
                let blink_enabled = self.ivars().state.borrow().config.blink_interval_secs > 0;
                if blink_active {
                    match style {
                        BlinkStyle::PeekAndFade => {
                            let (alpha, slide, blink, wing, tilt) = blink_peek_pose(blink_progress);
                            ov.show(
                                position,
                                BlinkViewData {
                                    mascot,
                                    pose: MascotPose {
                                        blink,
                                        gaze_x: 0.0,
                                        gaze_y: 0.04,
                                        wing_lift: wing,
                                        breath: (total_time * 3.0).sin() * 0.015,
                                        ear_perk: blink * 0.35,
                                        tilt,
                                        sparkle: blink * 0.9,
                                        alpha: alpha * opacity,
                                        show_perch: false,
                                        show_soft_halo: true,
                                        time: total_time,
                                    },
                                    slide_offset: slide,
                                    badge_alpha: alpha * 0.95,
                                    slide_dir_y: -1.0,
                                },
                            );
                        }
                        BlinkStyle::Perched => {
                            let blink = perched_blink_amount(blink_progress);
                            ov.show(
                                position,
                                BlinkViewData {
                                    mascot,
                                    pose: MascotPose {
                                        blink,
                                        gaze_x: (total_time * 0.4).sin() * 0.16,
                                        gaze_y: 0.0,
                                        wing_lift: blink * 0.22,
                                        breath: (total_time * 1.8).sin() * 0.02,
                                        ear_perk: blink * 0.25,
                                        tilt: (total_time * 0.7).sin() * 0.025,
                                        sparkle: blink * 0.85,
                                        alpha: opacity * 0.92,
                                        show_perch: true,
                                        show_soft_halo: true,
                                        time: total_time,
                                    },
                                    slide_offset: 0.0,
                                    badge_alpha: (blink * 1.2).min(0.92),
                                    slide_dir_y: -1.0,
                                },
                            );
                        }
                    }
                } else if style == BlinkStyle::Perched && blink_enabled && !paused {
                    ov.show(
                        position,
                        BlinkViewData {
                            mascot,
                            pose: MascotPose {
                                blink: 0.0,
                                gaze_x: (total_time * 0.4).sin() * 0.18,
                                gaze_y: (total_time * 0.25).cos() * 0.06,
                                wing_lift: 0.0,
                                breath: (total_time * 1.8).sin() * 0.02,
                                ear_perk: (total_time * 0.9).sin() * 0.12,
                                tilt: (total_time * 0.6).sin() * 0.02,
                                sparkle: 0.0,
                                alpha: opacity * 0.76,
                                show_perch: true,
                                show_soft_halo: true,
                                time: total_time,
                            },
                            slide_offset: 0.0,
                            badge_alpha: 0.0,
                            slide_dir_y: -1.0,
                        },
                    );
                }
            }
        } else if events.end_blink {
            if let Some(ov) = self.ivars().blink_overlay.borrow().as_ref() {
                ov.hide();
            }
        }

        // Refresh menu bar status text roughly once per second (every 30 ticks).
        if ((total_time * 30.0) as u64) % 30 == 0 {
            self.refresh_menu_state();
        }
    }

    fn show_look_away_overlay(&self, now: Instant) {
        if let Some(ov) = self.ivars().blink_overlay.borrow().as_ref() {
            ov.hide();
        }
        let s = self.ivars().state.borrow();
        let data = LookAwayViewData {
            mascot: s.config.mascot,
            progress: s.break_progress(now),
            secs_left: s.break_remaining_secs(now).ceil() as u64,
            time: s.total_time,
            mascot_blink: 0.0,
            fade_alpha: 0.05,
            tip_index: (s.breaks_completed as usize) % TIPS.len(),
            is_primary: true,
        };
        drop(s);
        if let Some(ov) = self.ivars().look_away_overlay.borrow().as_ref() {
            ov.show(self.as_ref(), data);
        }
    }

    fn hide_all_overlays(&self) {
        if let Some(ov) = self.ivars().blink_overlay.borrow().as_ref() {
            ov.hide();
        }
        if let Some(ov) = self.ivars().look_away_overlay.borrow().as_ref() {
            ov.hide();
        }
    }

    fn play_chime(&self) {
        if !self.ivars().state.borrow().config.sound_enabled {
            return;
        }
        platform::play_chime();
    }
}
