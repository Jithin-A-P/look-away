use std::time::Instant;

use objc2::rc::Retained;
use objc2::runtime::AnyObject;
use objc2::{sel, DefinedClass, MainThreadOnly};
use objc2_app_kit::{
    NSControlStateValueOff, NSControlStateValueOn, NSMenu, NSMenuItem, NSStatusBar,
    NSVariableStatusItemLength,
};
use objc2_foundation::{MainThreadMarker, NSString};

use crate::config::{
    BlinkPosition, BlinkStyle, BLINK_PRESETS, LOOK_AWAY_DURATIONS, LOOK_AWAY_PRESETS,
};
use crate::mascots::{create_menu_bar_icon, Mascot};
use crate::state::format_duration_short;

use super::AppDelegate;

impl AppDelegate {
    pub(super) fn setup_status_bar(&self, mtm: MainThreadMarker) {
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

    pub(super) fn rebuild_menu(&self) {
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
        let pause_item = self.make_item(
            mtm,
            "Pause Reminders",
            sel!(togglePause:),
            0,
            target_obj,
            false,
        );
        menu.addItem(&pause_item);
        *self.ivars().pause_item.borrow_mut() = Some(pause_item);

        menu.addItem(&self.make_item(
            mtm,
            "Pause for 30 Minutes",
            sel!(pause30Min:),
            0,
            target_obj,
            false,
        ));
        menu.addItem(&self.make_item(
            mtm,
            "Pause for 1 Hour",
            sel!(pause1Hour:),
            0,
            target_obj,
            false,
        ));

        menu.addItem(&NSMenuItem::separatorItem(mtm));

        // Instant previews.
        menu.addItem(&self.make_item(
            mtm,
            "Preview Blink Reminder",
            sel!(previewBlink:),
            0,
            target_obj,
            false,
        ));
        menu.addItem(&self.make_item(
            mtm,
            "Take Look-Away Break Now",
            sel!(previewBreak:),
            0,
            target_obj,
            false,
        ));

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

        menu.addItem(&self.make_item(
            mtm,
            "Quit LookAway",
            sel!(quitApp:),
            0,
            target_obj,
            false,
        ));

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

    pub(super) fn refresh_menu_state(&self) {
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
                format!(
                    "Look-away break ({}s left)",
                    s.break_remaining_secs(now).ceil() as u64
                )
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
}
