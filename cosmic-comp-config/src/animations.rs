// SPDX-License-Identifier: GPL-3.0-only

use std::time::Duration;

use serde::{Deserialize, Serialize};

/// The animations of Cosmic Plus. Without them, windows and popups behave like in normal COSMIC.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct AnimationsConfig {
    /// Off if they were not picked when Cosmic Plus was installed
    pub enabled: bool,
    /// Hidden windows fall into their icon like into a black hole, and come back out of it
    pub hide: bool,
    /// Closed windows vanish in a whirlpool
    pub close: bool,
    /// New windows pop up
    pub open: bool,
    /// Popups of the bar, the app library and the launcher slide in and out
    pub popups: bool,
    /// 1 is normal, 2 is twice as fast
    pub speed: f32,
}

impl Default for AnimationsConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            hide: true,
            close: true,
            open: true,
            popups: true,
            speed: 1.0,
        }
    }
}

impl AnimationsConfig {
    pub const SPEED: std::ops::RangeInclusive<f32> = 0.25..=3.0;

    /// What really runs. The file can be edited by hand, so nothing in it is trusted to be in range.
    pub fn effective(self) -> Self {
        Self {
            enabled: self.enabled,
            hide: self.enabled && self.hide,
            close: self.enabled && self.close,
            open: self.enabled && self.open,
            popups: self.enabled && self.popups,
            speed: if self.speed.is_nan() {
                1.0
            } else {
                self.speed.clamp(*Self::SPEED.start(), *Self::SPEED.end())
            },
        }
    }

    /// How long something takes that normally takes this long.
    pub fn takes(&self, normal: Duration) -> Duration {
        normal.div_f32(self.speed)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nothing_runs_when_it_was_not_picked() {
        // what the installer writes
        let parsed: AnimationsConfig = ron::from_str("(enabled: false)").unwrap();
        let real = parsed.effective();
        assert_eq!([real.hide, real.close, real.open, real.popups], [false; 4]);
        assert_eq!(AnimationsConfig::default().effective(), Default::default());
    }

    #[test]
    fn broken_speed_is_limited() {
        for (speed, millis) in [
            (2.0, 100),
            (0.5, 400),
            (0.0, 800),
            (-1.0, 800),
            (f32::NAN, 200),
        ] {
            let config = AnimationsConfig {
                speed,
                ..Default::default()
            };
            let real = config.effective().takes(Duration::from_millis(200));
            assert_eq!(real.as_millis(), millis, "{speed}");
        }
    }
}
