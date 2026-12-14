//! How far a mouse-wheel notch scrolls (#444, #186), and ↓ / ↑ with it (#985).
//!
//! PDFgear: the speed is a percentage of the platform's normal speed, 10 to 200, instead of
//! Slow / Normal / Fast. The old names still work as presets (50, 100, 200), and saved settings that
//! hold a name or a number both load.
//!
//! macOS already accelerates line deltas, and browsers there scroll about that far per line,
//! but on Windows and Linux winit reports one line per notch, where browsers scroll about
//! 100 pixels, so the desktop default is larger than a text line. The canvas reads the two
//! distances through its navigation options.

use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// The user's choice, as a percentage of the platform's normal speed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ScrollSpeed(u16);

/// Points one wheel line scrolls at Normal speed.
const NORMAL_LINE_POINTS: f32 = if cfg!(target_arch = "wasm32") {
    // The browser's line deltas, which egui already scales for the web.
    8.0
} else if cfg!(target_os = "macos") {
    40.0
} else {
    100.0
};

/// Points one arrow-key step scrolls at Normal speed.
const KEY_LINE_POINTS: f32 = 40.0;

#[allow(non_upper_case_globals)]
impl ScrollSpeed {
    /// The lowest and highest percentage.
    pub const MIN_PERCENT: u16 = 10;
    pub const MAX_PERCENT: u16 = 200;

    /// The old three choices, kept as presets.
    pub const Slow: Self = Self(50);
    pub const Normal: Self = Self(100);
    pub const Fast: Self = Self(200);

    pub const ALL: [Self; 3] = [Self::Slow, Self::Normal, Self::Fast];

    /// A speed of `percent`, held to the 10 to 200 range.
    pub fn from_percent(percent: i64) -> Self {
        Self(percent.clamp(i64::from(Self::MIN_PERCENT), i64::from(Self::MAX_PERCENT)) as u16)
    }

    /// The speed as a percentage of Normal.
    pub fn percent(self) -> u16 {
        self.0
    }

    pub fn label(self) -> &'static str {
        match self.0 {
            50 => "Slow",
            100 => "Normal",
            200 => "Fast",
            _ => "Custom",
        }
    }

    /// This speed relative to Normal.
    pub fn factor(self) -> f32 {
        f32::from(self.0) / 100.0
    }

    /// Points one wheel line scrolls.
    pub fn wheel_line(self) -> f32 {
        NORMAL_LINE_POINTS * self.factor()
    }

    /// Points one arrow-key step scrolls.
    pub fn key_line(self) -> f32 {
        KEY_LINE_POINTS * self.factor()
    }

    /// A preset name (slow, normal, fast) or a percentage from 10 to 200, with or without a `%`.
    pub fn parse(value: &str) -> Option<Self> {
        let value = value.trim();
        if let Some(preset) = Self::ALL.into_iter().find(|s| s.label().eq_ignore_ascii_case(value)) {
            return Some(preset);
        }
        let percent: u16 = value.trim_end_matches('%').trim().parse().ok()?;
        (Self::MIN_PERCENT..=Self::MAX_PERCENT).contains(&percent).then_some(Self(percent))
    }
}

impl Default for ScrollSpeed {
    fn default() -> Self {
        Self::Normal
    }
}

impl Serialize for ScrollSpeed {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_u16(self.0)
    }
}

impl<'de> Deserialize<'de> for ScrollSpeed {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        #[derive(Deserialize)]
        #[serde(untagged)]
        enum Saved {
            Percent(f64),
            Name(String),
        }
        match Saved::deserialize(deserializer)? {
            Saved::Percent(p) if p.is_finite() => Ok(Self::from_percent(p.round() as i64)),
            Saved::Percent(_) => Ok(Self::Normal),
            Saved::Name(n) => Self::parse(&n).ok_or_else(|| serde::de::Error::custom("scroll speed must be slow, normal, fast, or 10 to 200")),
        }
    }
}
