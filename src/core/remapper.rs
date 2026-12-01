use super::canonical::{Axis, AxisRange, Button};
use super::profile::{ButtonMap, Profile};
use std::collections::HashMap;

#[derive(Debug, Clone, Copy)]
pub struct AxisTransform {
    pub invert: bool,
    pub deadzone: f32,
    pub curve: f32,
}

impl Default for AxisTransform {
    fn default() -> Self {
        Self { invert: false, deadzone: 0.0, curve: 1.0 }
    }
}

impl AxisTransform {
    pub fn apply(&self, value: i32, range: AxisRange) -> i32 {
        let (min, max) = match range {
            AxisRange::Stick => (-32768.0_f32, 32767.0_f32),
            AxisRange::Trigger => (0.0, 255.0),
            AxisRange::Dpad => (-1.0, 1.0),
        };
        let mut v = value as f32;
        if self.invert {
            v = max + min - v;
        }

        if matches!(range, AxisRange::Stick | AxisRange::Dpad) && self.deadzone > 0.0 {
            let center = (max + min) / 2.0;
            let half = (max - min) / 2.0;
            let norm = (v - center) / half;
            let abs = norm.abs();
            if abs < self.deadzone {
                v = center;
            } else {
                let rescaled = (abs - self.deadzone) / (1.0 - self.deadzone);
                let signed = rescaled.copysign(norm);
                v = center + signed * half;
            }
        }

        if (self.curve - 1.0).abs() > f32::EPSILON {
            match range {
                AxisRange::Stick | AxisRange::Dpad => {
                    let center = (max + min) / 2.0;
                    let half = (max - min) / 2.0;
                    let norm = ((v - center) / half).clamp(-1.0, 1.0);
                    let shaped = norm.abs().powf(self.curve).copysign(norm);
                    v = center + shaped * half;
                }
                AxisRange::Trigger => {
                    let norm = (v / max).clamp(0.0, 1.0);
                    v = norm.powf(self.curve) * max;
                }
            }
        }

        range.clamp(v.round() as i32)
    }
}

#[derive(Debug, Clone, Default)]
pub struct AxisMappings {
    pub mappings: HashMap<Axis, Axis>,
    pub transforms: HashMap<Axis, AxisTransform>,
}

pub struct Remapper {
    custom_buttons: HashMap<String, HashMap<Button, Button>>,
    custom_axes: HashMap<String, AxisMappings>,
}

impl Remapper {
    pub fn new() -> Self {
        let mut custom_buttons = HashMap::new();
        let mut custom_axes = HashMap::new();
        for i in 1..=4 {
            let key = format!("Joystick {i}");
            custom_buttons.insert(key.clone(), HashMap::new());
            custom_axes.insert(key, AxisMappings::default());
        }
        Self { custom_buttons, custom_axes }
    }

    pub fn map_button(&self, profile: &Profile, player: &str, physical: Button) -> Button {
        if let Some(m) = self.custom_buttons.get(player) {
            if let Some(v) = m.get(&physical) {
                return *v;
            }
        }
        if let Some(pm) = profile.player_mappings.get(player) {
            if let Some(v) = pm.get(physical.as_str()).and_then(|s| Button::from_str(s)) {
                return v;
            }
        }
        if let Some(v) = profile.buttons.get(physical.as_str()).and_then(|s| Button::from_str(s)) {
            return v;
        }
        physical
    }

    pub fn map_axis(&self, profile: &Profile, player: &str, physical: Axis, raw_value: i32) -> (Axis, i32) {
        let _ = profile;
        let transform = self
            .custom_axes
            .get(player)
            .and_then(|m| m.transforms.get(&physical))
            .copied()
            .unwrap_or_default();

        let virtual_axis = self
            .custom_axes
            .get(player)
            .and_then(|m| m.mappings.get(&physical))
            .copied()
            .unwrap_or(physical);

        let value = transform.apply(raw_value, virtual_axis.range());
        (virtual_axis, value)
    }

    pub fn set_button_mapping(&mut self, player: &str, physical: Button, virtual_: Button) -> bool {
        self.custom_buttons
            .get_mut(player)
            .map(|m| { m.insert(physical, virtual_); true })
            .unwrap_or(false)
    }

    pub fn remove_button_mapping(&mut self, player: &str, physical: Button) -> bool {
        self.custom_buttons
            .get_mut(player)
            .map(|m| m.remove(&physical).is_some())
            .unwrap_or(false)
    }

    pub fn set_axis_transform(&mut self, player: &str, axis: Axis, t: AxisTransform) -> bool {
        self.custom_axes
            .get_mut(player)
            .map(|m| { m.transforms.insert(axis, t); true })
            .unwrap_or(false)
    }

    pub fn clear_player(&mut self, player: &str) -> bool {
        let mut ok = false;
        if let Some(m) = self.custom_buttons.get_mut(player) { m.clear(); ok = true; }
        if let Some(m) = self.custom_axes.get_mut(player) { m.mappings.clear(); m.transforms.clear(); ok = true; }
        ok
    }

    pub fn to_player_mappings(&self, player: &str) -> Option<ButtonMap> {
        self.custom_buttons.get(player).map(|m| {
            m.iter()
                .map(|(k, v)| (k.as_str().to_string(), v.as_str().to_string()))
                .collect()
        })
    }
}

impl Default for Remapper {
    fn default() -> Self { Self::new() }
}
