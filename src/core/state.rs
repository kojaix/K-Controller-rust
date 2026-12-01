use super::canonical::{Axis, Button, CanonicalEvent, PlayerId};

#[derive(Debug, Clone)]
pub struct ControllerState {
    pub player: PlayerId,
    pub buttons: [bool; Button::ALL.len()],
    pub axes: [i32; Axis::ALL.len()],
}

impl ControllerState {
    pub fn new(player: PlayerId) -> Self {
        Self {
            player,
            buttons: [false; Button::ALL.len()],
            axes: [0i32; Axis::ALL.len()],
        }
    }

    pub fn apply(&mut self, ev: &CanonicalEvent) -> bool {
        match ev {
            CanonicalEvent::Button { player, button, pressed } if *player == self.player => {
                let slot = &mut self.buttons[*button as usize];
                if *slot != *pressed {
                    *slot = *pressed;
                    true
                } else {
                    false
                }
            }
            CanonicalEvent::Axis { player, axis, value } if *player == self.player => {
                let normalized = axis.range().clamp(*value);
                let slot = &mut self.axes[*axis as usize];
                if *slot != normalized {
                    *slot = normalized;
                    true
                } else {
                    false
                }
            }
            _ => false,
        }
    }

    pub fn button(&self, b: Button) -> bool { self.buttons[b as usize] }
    pub fn axis(&self, a: Axis) -> i32 { self.axes[a as usize] }

    pub fn set_button(&mut self, b: Button, pressed: bool) -> bool {
        let slot = &mut self.buttons[b as usize];
        if *slot != pressed { *slot = pressed; true } else { false }
    }

    pub fn set_axis(&mut self, a: Axis, value: i32) -> bool {
        let normalized = a.range().clamp(value);
        let slot = &mut self.axes[a as usize];
        if *slot != normalized { *slot = normalized; true } else { false }
    }

    pub fn snapshot(&self) -> StateSnapshot {
        StateSnapshot {
            player: self.player,
            buttons: self.buttons,
            axes: self.axes,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StateSnapshot {
    pub player: PlayerId,
    pub buttons: [bool; Button::ALL.len()],
    pub axes: [i32; Axis::ALL.len()],
}

impl StateSnapshot {
    pub fn pressed_buttons(&self) -> Vec<Button> {
        Button::ALL.iter().copied().filter(|b| self.buttons[*b as usize]).collect()
    }

    pub fn axes_map(&self) -> Vec<(&'static str, i32)> {
        Axis::ALL.iter().map(|a| (a.as_str(), self.axes[*a as usize])).collect()
    }
}
