use std::cell::RefCell;
use std::time::{Duration, Instant};

use objc2::rc::Retained;
use objc2::runtime::AnyObject;
use objc2::{define_class, msg_send, sel, DefinedClass, MainThreadOnly};
use objc2_app_kit::{
    NSAlert, NSApplication, NSApplicationDelegate, NSControlStateValueOff, NSControlStateValueOn,
    NSMenu, NSMenuItem, NSSound, NSStatusBar, NSStatusItem, NSVariableStatusItemLength,
    NSWorkspace,
};
use objc2_core_graphics::{CGEventSource, CGEventSourceStateID, CGEventType};
use objc2_foundation::{MainThreadMarker, NSNotification, NSObject, NSObjectProtocol, NSString, NSTimer, NSURL};

use crate::config::{
    BlinkPosition, BlinkStyle, Config, Mascot, BLINK_PRESETS, LOOK_AWAY_DURATIONS,
    LOOK_AWAY_PRESETS,
};
use crate::mascot::{create_menu_bar_icon, MascotPose};
use crate::overlay::{BlinkOverlay, BlinkViewData, LookAwayOverlay, LookAwayViewData};
use crate::state::{
    blink_peek_pose, ease_out_cubic, format_duration_short, perched_blink_amount, SchedulerState,
    BLINK_PEEK_DURATION, BLINK_PERCHED_PULSE_DURATION,
};

#[derive(Debug, Clone, Copy)]
pub enum LaunchAction {
    Normal,
    PreviewBlink,
    PreviewBreak,
}

pub struct AppDelegateIvars {
    state: RefCell<SchedulerState>,
    status_item: RefCell<Option<Retained<NSStatusItem>>>,
    status_label_item: RefCell<Option<Retained<NSMenuItem>>>,
    pause_item: RefCell<Option<Retained<NSMenuItem>>>,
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
            let mtm = self.mtm();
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

        #[unsafe(method(openConfigFolder:))]
        fn on_open_config_folder(&self, _sender: &AnyObject) {
            if let Some(dir) = Config::config_dir() {
                let _ = std::fs::create_dir_all(&dir);
                if let Some(cfg_path) = Config::config_path() {
                    if !cfg_path.exists() {
                        let _ = self.ivars().state.borrow().config.save();
                    }
                }
                if let Some(url_str) = dir.to_str() {
                    let ns_path = NSString::from_str(url_str);
                    let url = NSURL::fileURLWithPath(&ns_path);
                    NSWorkspace::sharedWorkspace().openURL(&url);
                }
            }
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

    fn setup_status_bar(&self, mtm: MainThreadMarker) {
        let bar = NSStatusBar::systemStatusBar();
        let item = bar.statusItemWithLength(NSVariableStatusItemLength);
        if let Some(btn) = item.button(mtm) {
            let mascot = self.ivars().state.borrow().config.mascot;
            let icon = create_menu_bar_icon(mascot, false);
            btn.setImage(Some(&icon));
            btn.setToolTip(Some(&NSString::from_str(&format!(
                "LookAway — {} Eye Care",
                mascot.name()
            ))));
        }
        *self.ivars().status_item.borrow_mut() = Some(item);
        self.rebuild_menu();
    }

    fn rebuild_menu(&self) {
        let mtm = self.mtm();
        let menu = NSMenu::new(mtm);
        menu.setAutoenablesItems(false);

        let target_obj: &AnyObject = self.as_ref();

        // Live status row (disabled info item).
        let status_line = NSMenuItem::new(mtm);
        status_line.setEnabled(false);
        menu.addItem(&status_line);
        *self.ivars().status_label_item.borrow_mut() = Some(status_line);

        menu.addItem(&NSMenuItem::separatorItem(mtm));

        // Pause / Resume controls.
        let pause_item = self.make_item(mtm, "Pause Reminders", sel!(togglePause:), 0, target_obj, false);
        menu.addItem(&pause_item);
        *self.ivars().pause_item.borrow_mut() = Some(pause_item);

        menu.addItem(&self.make_item(mtm, "Pause for 30 Minutes", sel!(pause30Min:), 0, target_obj, false));
        menu.addItem(&self.make_item(mtm, "Pause for 1 Hour", sel!(pause1Hour:), 0, target_obj, false));

        menu.addItem(&NSMenuItem::separatorItem(mtm));

        // Instant previews.
        menu.addItem(&self.make_item(mtm, "Preview Blink Reminder", sel!(previewBlink:), 0, target_obj, false));
        menu.addItem(&self.make_item(mtm, "Take Look-Away Break Now", sel!(previewBreak:), 0, target_obj, false));

        menu.addItem(&NSMenuItem::separatorItem(mtm));

        // Config submenus.
        let cfg = self.ivars().state.borrow().config.clone();

        let avatar_menu = NSMenu::new(mtm);
        for (i, mascot) in Mascot::all().iter().enumerate() {
            avatar_menu.addItem(&self.make_item(
                mtm,
                mascot.menu_label(),
                sel!(setMascot:),
                i as isize,
                target_obj,
                cfg.mascot == *mascot,
            ));
        }
        let avatar_parent = NSMenuItem::new(mtm);
        avatar_parent.setTitle(&NSString::from_str("Avatar"));
        avatar_parent.setSubmenu(Some(&avatar_menu));
        menu.addItem(&avatar_parent);

        menu.addItem(&NSMenuItem::separatorItem(mtm));

        let blink_menu = NSMenu::new(mtm);
        for &(secs, label) in BLINK_PRESETS {
            blink_menu.addItem(&self.make_item(
                mtm,
                label,
                sel!(setBlinkInterval:),
                secs as isize,
                target_obj,
                cfg.blink_interval_secs == secs,
            ));
        }
        let blink_parent = NSMenuItem::new(mtm);
        blink_parent.setTitle(&NSString::from_str("Blink Interval"));
        blink_parent.setSubmenu(Some(&blink_menu));
        menu.addItem(&blink_parent);

        let style_menu = NSMenu::new(mtm);
        style_menu.addItem(&self.make_item(
            mtm,
            BlinkStyle::PeekAndFade.label(),
            sel!(setBlinkStyle:),
            0,
            target_obj,
            cfg.blink_style == BlinkStyle::PeekAndFade,
        ));
        style_menu.addItem(&self.make_item(
            mtm,
            BlinkStyle::Perched.label(),
            sel!(setBlinkStyle:),
            1,
            target_obj,
            cfg.blink_style == BlinkStyle::Perched,
        ));
        let style_parent = NSMenuItem::new(mtm);
        style_parent.setTitle(&NSString::from_str("Blink Style"));
        style_parent.setSubmenu(Some(&style_menu));
        menu.addItem(&style_parent);

        let pos_menu = NSMenu::new(mtm);
        for (i, pos) in BlinkPosition::all().iter().enumerate() {
            pos_menu.addItem(&self.make_item(
                mtm,
                pos.label(),
                sel!(setBlinkPosition:),
                i as isize,
                target_obj,
                cfg.blink_position == *pos,
            ));
        }
        let pos_parent = NSMenuItem::new(mtm);
        pos_parent.setTitle(&NSString::from_str("Blink Position"));
        pos_parent.setSubmenu(Some(&pos_menu));
        menu.addItem(&pos_parent);

        let look_menu = NSMenu::new(mtm);
        for &(secs, label) in LOOK_AWAY_PRESETS {
            look_menu.addItem(&self.make_item(
                mtm,
                label,
                sel!(setLookAwayInterval:),
                secs as isize,
                target_obj,
                cfg.look_away_interval_secs == secs,
            ));
        }
        let look_parent = NSMenuItem::new(mtm);
        look_parent.setTitle(&NSString::from_str("Look-Away Interval"));
        look_parent.setSubmenu(Some(&look_menu));
        menu.addItem(&look_parent);

        let dur_menu = NSMenu::new(mtm);
        for &(secs, label) in LOOK_AWAY_DURATIONS {
            dur_menu.addItem(&self.make_item(
                mtm,
                label,
                sel!(setLookAwayDuration:),
                secs as isize,
                target_obj,
                cfg.look_away_duration_secs == secs,
            ));
        }
        let dur_parent = NSMenuItem::new(mtm);
        dur_parent.setTitle(&NSString::from_str("Break Duration"));
        dur_parent.setSubmenu(Some(&dur_menu));
        menu.addItem(&dur_parent);

        menu.addItem(&self.make_item(
            mtm,
            "Gentle Break Chime",
            sel!(toggleSound:),
            0,
            target_obj,
            cfg.sound_enabled,
        ));

        menu.addItem(&NSMenuItem::separatorItem(mtm));

        menu.addItem(&self.make_item(
            mtm,
            "Research & Interval Science…",
            sel!(showResearchStats:),
            0,
            target_obj,
            false,
        ));
        menu.addItem(&self.make_item(
            mtm,
            "Open Settings Folder",
            sel!(openConfigFolder:),
            0,
            target_obj,
            false,
        ));

        menu.addItem(&NSMenuItem::separatorItem(mtm));

        menu.addItem(&self.make_item(mtm, "Quit LookAway", sel!(quitApp:), 0, target_obj, false));

        if let Some(item) = self.ivars().status_item.borrow().as_ref() {
            item.setMenu(Some(&menu));
        }

        self.refresh_menu_state();
    }

    fn make_item(
        &self,
        mtm: MainThreadMarker,
        title: &str,
        action: objc2::runtime::Sel,
        tag: isize,
        target: &AnyObject,
        checked: bool,
    ) -> Retained<NSMenuItem> {
        let item = unsafe {
            NSMenuItem::initWithTitle_action_keyEquivalent(
                NSMenuItem::alloc(mtm),
                &NSString::from_str(title),
                Some(action),
                &NSString::from_str(""),
            )
        };
        unsafe { item.setTarget(Some(target)) };
        item.setTag(tag);
        item.setState(if checked {
            NSControlStateValueOn
        } else {
            NSControlStateValueOff
        });
        item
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
        let idle_secs = query_system_idle_secs();

        let (events, mascot, style, opacity, position, paused, total_time, blink_active, blink_progress, look_away_active, break_progress, secs_left, breaks_completed) = {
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
                let tip_index = (breaks_completed as usize) % 4;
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
            tip_index: (s.breaks_completed as usize) % 4,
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

    fn refresh_menu_state(&self) {
        let now = Instant::now();
        let (mascot, paused, status_text) = {
            let s = self.ivars().state.borrow();
            let mascot = s.config.mascot;
            let paused = s.is_paused(now);
            let txt = if let Some(pause_msg) = s.format_pause_remaining(now) {
                format!("{pause_msg}  •  {} is resting", mascot.name())
            } else if s.last_idle_reset {
                "Idle detected — timers ready".to_string()
            } else if s.look_away_active {
                format!("Look-away break ({}s left)", s.break_remaining_secs(now).ceil() as u64)
            } else {
                let look_str = match s.look_away_remaining_secs() {
                    Some(rem) => format!("Break in {}", format_duration_short(rem.ceil() as u64)),
                    None => "Breaks off".to_string(),
                };
                let blink_str = if s.config.blink_interval_secs > 0 {
                    format!("Blink every {}s", s.config.blink_interval_secs)
                } else {
                    "Blink off".to_string()
                };
                format!("{look_str}  •  {blink_str}")
            };
            (mascot, paused, txt)
        };

        if let Some(label_item) = self.ivars().status_label_item.borrow().as_ref() {
            label_item.setTitle(&NSString::from_str(&status_text));
        }
        if let Some(pause_item) = self.ivars().pause_item.borrow().as_ref() {
            pause_item.setTitle(&NSString::from_str(if paused {
                "Resume Reminders"
            } else {
                "Pause Reminders"
            }));
        }
        if let Some(status_item) = self.ivars().status_item.borrow().as_ref() {
            if let Some(btn) = status_item.button(self.mtm()) {
                let icon = create_menu_bar_icon(mascot, paused);
                btn.setImage(Some(&icon));
                btn.setToolTip(Some(&NSString::from_str(&format!(
                    "LookAway — {} Eye Care",
                    mascot.name()
                ))));
            }
        }
    }

    fn play_chime(&self) {
        if !self.ivars().state.borrow().config.sound_enabled {
            return;
        }
        if let Some(sound) = NSSound::soundNamed(&NSString::from_str("Glass")) {
            sound.setVolume(0.35);
            sound.play();
        }
    }
}

/// Queries macOS HID idle time (seconds since last keyboard/mouse/trackpad event).
fn query_system_idle_secs() -> f64 {
    CGEventSource::seconds_since_last_event_type(
        CGEventSourceStateID::HIDSystemState,
        CGEventType(!0u32), // kCGAnyInputEventType
    )
}
