use std::fs;
use std::path::PathBuf;

/// Selectable animated avatar shown in blink cues, look-away breaks, and the menu bar.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Mascot {
    #[default]
    Owl,
    Cat,
    Frog,
    Bunny,
    Dog,
}

impl Mascot {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Owl => "owl",
            Self::Cat => "cat",
            Self::Frog => "frog",
            Self::Bunny => "bunny",
            Self::Dog => "dog",
        }
    }

    pub fn from_str(s: &str) -> Option<Self> {
        match s.trim().to_ascii_lowercase().as_str() {
            "owl" => Some(Self::Owl),
            "cat" => Some(Self::Cat),
            "frog" => Some(Self::Frog),
            "bunny" => Some(Self::Bunny),
            "dog" => Some(Self::Dog),
            _ => None,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Owl => "Pipo",
            Self::Cat => "Momo",
            Self::Frog => "Boba",
            Self::Bunny => "Mochi",
            Self::Dog => "Miso",
        }
    }

    pub fn menu_label(self) -> &'static str {
        match self {
            Self::Owl => "Pipo the Owl (Default)",
            Self::Cat => "Momo the Cat",
            Self::Frog => "Boba the Frog",
            Self::Bunny => "Mochi the Bunny",
            Self::Dog => "Miso the Dog",
        }
    }

    pub fn all() -> [Self; 5] {
        [Self::Owl, Self::Cat, Self::Frog, Self::Bunny, Self::Dog]
    }
}

/// Screen corner or edge where the blink reminder mascot appears.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BlinkPosition {
    BottomRight,
    BottomLeft,
    TopRight,
    TopLeft,
    TopCenter,
}

impl BlinkPosition {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::BottomRight => "bottom_right",
            Self::BottomLeft => "bottom_left",
            Self::TopRight => "top_right",
            Self::TopLeft => "top_left",
            Self::TopCenter => "top_center",
        }
    }

    pub fn from_str(s: &str) -> Option<Self> {
        match s.trim() {
            "bottom_right" => Some(Self::BottomRight),
            "bottom_left" => Some(Self::BottomLeft),
            "top_right" => Some(Self::TopRight),
            "top_left" => Some(Self::TopLeft),
            "top_center" => Some(Self::TopCenter),
            _ => None,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::BottomRight => "Bottom Right",
            Self::BottomLeft => "Bottom Left",
            Self::TopRight => "Top Right",
            Self::TopLeft => "Top Left",
            Self::TopCenter => "Top Center",
        }
    }

    pub fn all() -> [Self; 5] {
        [
            Self::BottomRight,
            Self::BottomLeft,
            Self::TopRight,
            Self::TopLeft,
            Self::TopCenter,
        ]
    }
}

/// Visual behavior for the blink reminder mascot.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BlinkStyle {
    /// Glides in subtly for 1.6s, performs a deliberate full blink, and fades out.
    PeekAndFade,
    /// Stays softly perched in the chosen corner, breathing gently and blinking on interval.
    Perched,
}

impl BlinkStyle {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::PeekAndFade => "peek",
            Self::Perched => "perched",
        }
    }

    pub fn from_str(s: &str) -> Option<Self> {
        match s.trim() {
            "peek" => Some(Self::PeekAndFade),
            "perched" => Some(Self::Perched),
            _ => None,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::PeekAndFade => "Peek & Fade",
            Self::Perched => "Keep Mascot Perched",
        }
    }
}

/// User-configurable settings persisted to Application Support.
#[derive(Debug, Clone, PartialEq)]
pub struct Config {
    /// Selected animated avatar companion.
    pub mascot: Mascot,
    /// Seconds between blink cues (0 disables blink reminders).
    /// Research default: 8s — right before tear film breakup (5–10s) and less intrusive than 5s.
    pub blink_interval_secs: u64,
    /// How the blink mascot appears on screen.
    pub blink_style: BlinkStyle,
    /// Corner/edge for the blink mascot overlay.
    pub blink_position: BlinkPosition,
    /// Opacity of the blink overlay (0.35..=1.0).
    pub blink_opacity: f64,
    /// Seconds between look-away breaks (0 disables look-away reminders).
    /// Research default: 1200s (20 minutes — the 20-20-20 rule).
    pub look_away_interval_secs: u64,
    /// Duration of each look-away break in seconds.
    /// Research default: 20s (20-20-20 rule).
    pub look_away_duration_secs: u64,
    /// Automatically pause/reset the 20-min timer when user is idle for this many seconds.
    pub idle_reset_secs: u64,
    /// Play a gentle macOS system chime when a look-away break starts/ends.
    pub sound_enabled: bool,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            mascot: Mascot::default(),
            blink_interval_secs: 8,
            blink_style: BlinkStyle::PeekAndFade,
            blink_position: BlinkPosition::BottomRight,
            blink_opacity: 0.92,
            look_away_interval_secs: 20 * 60,
            look_away_duration_secs: 20,
            idle_reset_secs: 120,
            sound_enabled: false,
        }
    }
}

impl Config {
    pub fn config_dir() -> Option<PathBuf> {
        let home = std::env::var_os("HOME")?;
        Some(
            PathBuf::from(home)
                .join("Library")
                .join("Application Support")
                .join("LookAway"),
        )
    }

    pub fn config_path() -> Option<PathBuf> {
        Some(Self::config_dir()?.join("config.conf"))
    }

    pub fn load() -> Self {
        let Some(path) = Self::config_path() else {
            return Self::default();
        };
        let Ok(contents) = fs::read_to_string(path) else {
            return Self::default();
        };
        Self::parse(&contents)
    }

    pub fn save(&self) -> Result<(), String> {
        let Some(dir) = Self::config_dir() else {
            return Err("HOME directory not set".to_string());
        };
        fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
        let path = dir.join("config.conf");
        fs::write(path, self.serialize()).map_err(|e| e.to_string())
    }

    pub fn serialize(&self) -> String {
        format!(
            "# LookAway settings\n\
             # Avatar companion: owl (Pipo), cat (Momo), frog (Boba), bunny (Mochi), dog (Miso)\n\
             mascot={}\n\
             # Blink interval in seconds (0 = off; research: 5s clinical trial, 8s balanced, 10s gentle)\n\
             blink_interval_secs={}\n\
             blink_style={}\n\
             blink_position={}\n\
             blink_opacity={:.2}\n\
             # Look-away interval in seconds (0 = off; 20-20-20 rule = 1200)\n\
             look_away_interval_secs={}\n\
             look_away_duration_secs={}\n\
             idle_reset_secs={}\n\
             sound_enabled={}\n",
            self.mascot.as_str(),
            self.blink_interval_secs,
            self.blink_style.as_str(),
            self.blink_position.as_str(),
            self.blink_opacity.clamp(0.35, 1.0),
            self.look_away_interval_secs,
            self.look_away_duration_secs,
            self.idle_reset_secs,
            self.sound_enabled,
        )
    }

    pub fn parse(text: &str) -> Self {
        let mut cfg = Self::default();
        for line in text.lines() {
            let trimmed = line.trim();
            if trimmed.is_empty() || trimmed.starts_with('#') {
                continue;
            }
            let Some((key, value)) = trimmed.split_once('=') else {
                continue;
            };
            let key = key.trim();
            let val = value.trim();
            match key {
                "mascot" => {
                    if let Some(m) = Mascot::from_str(val) {
                        cfg.mascot = m;
                    }
                }
                "blink_interval_secs" => {
                    if let Ok(v) = val.parse::<u64>() {
                        cfg.blink_interval_secs = if v == 0 { 0 } else { v.clamp(3, 300) };
                    }
                }
                "blink_style" => {
                    if let Some(s) = BlinkStyle::from_str(val) {
                        cfg.blink_style = s;
                    }
                }
                "blink_position" => {
                    if let Some(p) = BlinkPosition::from_str(val) {
                        cfg.blink_position = p;
                    }
                }
                "blink_opacity" => {
                    if let Ok(v) = val.parse::<f64>() {
                        cfg.blink_opacity = v.clamp(0.35, 1.0);
                    }
                }
                "look_away_interval_secs" => {
                    if let Ok(v) = val.parse::<u64>() {
                        cfg.look_away_interval_secs = if v == 0 { 0 } else { v.clamp(30, 7200) };
                    }
                }
                "look_away_duration_secs" => {
                    if let Ok(v) = val.parse::<u64>() {
                        cfg.look_away_duration_secs = v.clamp(5, 120);
                    }
                }
                "idle_reset_secs" => {
                    if let Ok(v) = val.parse::<u64>() {
                        cfg.idle_reset_secs = v.clamp(30, 3600);
                    }
                }
                "sound_enabled" => {
                    cfg.sound_enabled = matches!(val, "true" | "1" | "yes");
                }
                _ => {}
            }
        }
        cfg
    }
}

pub const BLINK_PRESETS: &[(u64, &str)] = &[
    (5, "Every 5s — Clinical Trial (WinkWell)"),
    (8, "Every 8s — Balanced (Default)"),
    (10, "Every 10s — Gentle"),
    (15, "Every 15s — Light"),
    (0, "Off"),
];

pub const LOOK_AWAY_PRESETS: &[(u64, &str)] = &[
    (15 * 60, "Every 15 min"),
    (20 * 60, "Every 20 min — 20-20-20 Rule (Default)"),
    (30 * 60, "Every 30 min"),
    (45 * 60, "Every 45 min"),
    (0, "Off"),
];

pub const LOOK_AWAY_DURATIONS: &[(u64, &str)] = &[
    (15, "15 seconds"),
    (20, "20 seconds (Default)"),
    (30, "30 seconds"),
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trip_serialization() {
        let cfg = Config {
            mascot: Mascot::Frog,
            blink_interval_secs: 5,
            blink_style: BlinkStyle::Perched,
            blink_position: BlinkPosition::TopCenter,
            blink_opacity: 0.78,
            look_away_interval_secs: 1500,
            look_away_duration_secs: 30,
            idle_reset_secs: 180,
            sound_enabled: true,
        };
        let parsed = Config::parse(&cfg.serialize());
        assert_eq!(parsed, cfg);
    }

    #[test]
    fn mascot_parses_all_and_defaults_safely() {
        for m in Mascot::all() {
            assert_eq!(Mascot::from_str(m.as_str()), Some(m));
        }
        assert_eq!(Mascot::from_str("CAT"), Some(Mascot::Cat));
        assert_eq!(Mascot::from_str("DOG"), Some(Mascot::Dog));
        assert_eq!(Config::parse("mascot=unknown\n").mascot, Mascot::Owl);
        assert_eq!(Config::parse("blink_interval_secs=8\n").mascot, Mascot::Owl);
    }

    #[test]
    fn clamps_invalid_values() {
        let parsed = Config::parse(
            "blink_interval_secs=1\n\
             blink_opacity=2.5\n\
             look_away_interval_secs=5\n\
             look_away_duration_secs=999\n\
             unknown_key=foo\n",
        );
        assert_eq!(parsed.blink_interval_secs, 3);
        assert!((parsed.blink_opacity - 1.0).abs() < 1e-6);
        assert_eq!(parsed.look_away_interval_secs, 30);
        assert_eq!(parsed.look_away_duration_secs, 120);
    }
}
