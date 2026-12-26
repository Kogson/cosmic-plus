// SPDX-License-Identifier: GPL-3.0-only

use serde::{Deserialize, Serialize};

/// HolyGlint: light that shines on the outlines of windows, the bar and popups
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct GlintConfig {
    pub enabled: bool,
    pub color: [f32; 3],
    /// 0 to 1
    pub brightness: f32,
    /// How far the glint reaches, 1 is normal
    pub length: f32,
    /// Strength of the reflection on the opposite side, 0 to 1
    pub reflection: f32,
    /// Where the light is, as a fraction of the screen
    pub light: [f32; 2],
    pub windows: bool,
    pub bar: bool,
    /// A line around the bar that is open below, for bars without an outline of their own
    pub bar_outline: bool,
    pub popups: bool,
}

impl Default for GlintConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            color: [1.0; 3],
            brightness: 1.0,
            length: 1.0,
            reflection: 0.5,
            light: [0.5, 0.0],
            windows: true,
            bar: true,
            bar_outline: false,
            popups: true,
        }
    }
}

impl GlintConfig {
    pub const LENGTH: std::ops::RangeInclusive<f32> = 0.25..=3.0;

    /// The file can be edited by hand, so nothing in it is trusted to be in range.
    pub fn clamped(self) -> Self {
        let normal = Self::default();
        let limit = |value: f32, min: f32, max: f32, normal: f32| {
            if value.is_nan() {
                normal
            } else {
                value.clamp(min, max)
            }
        };
        let unit = |value, normal| limit(value, 0.0, 1.0, normal);
        Self {
            color: self.color.map(|c| unit(c, 1.0)),
            brightness: unit(self.brightness, normal.brightness),
            length: limit(
                self.length,
                *Self::LENGTH.start(),
                *Self::LENGTH.end(),
                normal.length,
            ),
            reflection: unit(self.reflection, normal.reflection),
            light: [
                unit(self.light[0], normal.light[0]),
                unit(self.light[1], normal.light[1]),
            ],
            ..self
        }
    }

    /// Where the glint sits on an outline of this size, and how far it reaches from there.
    /// Everything is in pixels from the outline's top left corner.
    pub fn spot(&self, size: [f32; 2], light: [f32; 2]) -> ([f32; 2], f32) {
        let center = size.map(|s| s / 2.0);
        let mut dir = [light[0] - center[0], light[1] - center[1]];
        if dir[0].abs() < 1.0 && dir[1].abs() < 1.0 {
            // the light is right in the middle and shines everywhere, so pick the top
            dir = [0.0, -1.0];
        }
        let steps = (center[0] / dir[0].abs().max(0.001)).min(center[1] / dir[1].abs().max(0.001));
        let spot = [center[0] + dir[0] * steps, center[1] + dir[1] * steps];
        let reach = (0.3 * (size[0] + size[1])).clamp(120.0, 420.0) * self.length;
        (spot, reach)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn broken_values_are_limited() {
        let broken = GlintConfig {
            color: [f32::NAN, -5.0, 1e9],
            brightness: f32::INFINITY,
            length: 0.0,
            reflection: f32::NAN,
            light: [-3.0, f32::NAN],
            ..Default::default()
        }
        .clamped();
        assert_eq!(broken.color, [1.0, 0.0, 1.0]);
        assert_eq!((broken.brightness, broken.length), (1.0, 0.25));
        assert_eq!((broken.reflection, broken.light), (0.5, [0.0, 0.0]));
        assert_eq!(GlintConfig::default().clamped(), GlintConfig::default());
    }

    #[test]
    fn missing_fields_use_defaults() {
        let parsed: GlintConfig = ron::from_str("(brightness: 0.5, someday: 3)").unwrap();
        assert_eq!(
            parsed,
            GlintConfig {
                brightness: 0.5,
                ..Default::default()
            }
        );
    }

    #[test]
    fn spot_faces_the_light() {
        // A 422x298 window with its middle at (380, 460) on a 1280 wide screen, measured in the approved build
        let ([x, y], reach) = GlintConfig::default().spot([422.0, 298.0], [471.0, -311.0]);
        assert_eq!((x.round(), y.round().abs()), (295.0, 0.0));
        assert_eq!(reach.round(), 216.0);
        // light to the right of it
        let ([x, y], _) = GlintConfig::default().spot([400.0, 200.0], [900.0, 100.0]);
        assert_eq!((x.round(), y.round()), (400.0, 100.0));
    }

    #[test]
    fn light_in_the_middle_still_lands_on_the_outline() {
        let (spot, _) = GlintConfig::default().spot([400.0, 200.0], [200.0, 100.0]);
        assert_eq!(spot, [200.0, 0.0]);
        for size in [[0.0, 0.0], [1.0, 1.0], [5120.0, 48.0]] {
            let ([x, y], reach) = GlintConfig::default().spot(size, [0.0, 0.0]);
            assert!(x.is_finite() && y.is_finite() && reach > 0.0, "{size:?}");
        }
    }
}
