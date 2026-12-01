use serde::{Deserialize, Serialize};
use std::fmt;

/// Identificador de jogador (1..=4).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub struct PlayerId(pub u8);

impl PlayerId {
    pub const fn new(n: u8) -> Option<Self> {
        if n >= 1 && n <= 4 { Some(PlayerId(n)) } else { None }
    }
    pub fn as_str(&self) -> String {
        format!("Joystick {}", self.0)
    }
}

impl fmt::Display for PlayerId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Joystick {}", self.0)
    }
}

/// Botões canônicos (13).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Button {
    A, B, X, Y,
    L1, R1, L2, R2,
    L3, R3,
    Select, Start, Home,
}

impl Button {
    pub const ALL: [Button; 13] = [
        Button::A, Button::B, Button::X, Button::Y,
        Button::L1, Button::R1, Button::L2, Button::R2,
        Button::L3, Button::R3,
        Button::Select, Button::Start, Button::Home,
    ];

    pub fn as_str(&self) -> &'static str {
        match self {
            Button::A => "A",
            Button::B => "B",
            Button::X => "X",
            Button::Y => "Y",
            Button::L1 => "L1",
            Button::R1 => "R1",
            Button::L2 => "L2",
            Button::R2 => "R2",
            Button::L3 => "L3",
            Button::R3 => "R3",
            Button::Select => "SELECT",
            Button::Start => "START",
            Button::Home => "HOME",
        }
    }

    pub fn from_str(s: &str) -> Option<Self> {
        Some(match s {
            "A" => Button::A,
            "B" => Button::B,
            "X" => Button::X,
            "Y" => Button::Y,
            "L1" => Button::L1,
            "R1" => Button::R1,
            "L2" => Button::L2,
            "R2" => Button::R2,
            "L3" => Button::L3,
            "R3" => Button::R3,
            "SELECT" => Button::Select,
            "START" => Button::Start,
            "HOME" => Button::Home,
            "CROSS" => Button::A,
            "CIRCLE" => Button::B,
            "TRIANGLE" => Button::Y,
            "SQUARE" => Button::X,
            "GUIDE" => Button::Home,
            _ => return None,
        })
    }
}

impl fmt::Display for Button {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// Eixos canônicos (8).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Axis {
    LeftStickX, LeftStickY,
    RightStickX, RightStickY,
    LeftTrigger, RightTrigger,
    DpadX, DpadY,
}

impl Axis {
    pub const ALL: [Axis; 8] = [
        Axis::LeftStickX, Axis::LeftStickY,
        Axis::RightStickX, Axis::RightStickY,
        Axis::LeftTrigger, Axis::RightTrigger,
        Axis::DpadX, Axis::DpadY,
    ];

    pub fn as_str(&self) -> &'static str {
        match self {
            Axis::LeftStickX => "LEFT_STICK_X",
            Axis::LeftStickY => "LEFT_STICK_Y",
            Axis::RightStickX => "RIGHT_STICK_X",
            Axis::RightStickY => "RIGHT_STICK_Y",
            Axis::LeftTrigger => "L2_AXIS",
            Axis::RightTrigger => "R2_AXIS",
            Axis::DpadX => "DPAD_X",
            Axis::DpadY => "DPAD_Y",
        }
    }

    pub fn from_str(s: &str) -> Option<Self> {
        Some(match s {
            "LEFT_STICK_X" => Axis::LeftStickX,
            "LEFT_STICK_Y" => Axis::LeftStickY,
            "RIGHT_STICK_X" => Axis::RightStickX,
            "RIGHT_STICK_Y" => Axis::RightStickY,
            "L2_AXIS" => Axis::LeftTrigger,
            "R2_AXIS" => Axis::RightTrigger,
            "DPAD_X" => Axis::DpadX,
            "DPAD_Y" => Axis::DpadY,
            _ => return None,
        })
    }

    pub fn range(&self) -> AxisRange {
        match self {
            Axis::LeftStickX | Axis::LeftStickY
            | Axis::RightStickX | Axis::RightStickY => AxisRange::Stick,
            Axis::LeftTrigger | Axis::RightTrigger => AxisRange::Trigger,
            Axis::DpadX | Axis::DpadY => AxisRange::Dpad,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AxisRange {
    Stick,
    Trigger,
    Dpad,
}

impl AxisRange {
    pub fn clamp(&self, value: i32) -> i32 {
        match self {
            AxisRange::Stick => value.clamp(-32768, 32767),
            AxisRange::Trigger => value.clamp(0, 255),
            AxisRange::Dpad => value.clamp(-1, 1),
        }
    }

    pub fn normalize(&self, value: i32, source_min: i32, source_max: i32) -> i32 {
        if source_max <= source_min {
            return self.clamp(value);
        }
        match self {
            AxisRange::Stick => {
                let t = (value - source_min) as f32 / (source_max - source_min) as f32;
                ((t * 65535.0) - 32768.0) as i32
            }
            AxisRange::Trigger => {
                let t = (value - source_min) as f32 / (source_max - source_min) as f32;
                (t * 255.0) as i32
            }
            AxisRange::Dpad => {
                if value < 0 { -1 } else if value > 0 { 1 } else { 0 }
            }
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CanonicalEvent {
    Button { player: PlayerId, button: Button, pressed: bool },
    Axis { player: PlayerId, axis: Axis, value: i32 },
    Connected { player: PlayerId, name: String, vendor: u16, product: u16 },
    Disconnected { player: PlayerId },
}

impl CanonicalEvent {
    pub fn player(&self) -> PlayerId {
        match self {
            CanonicalEvent::Button { player, .. }
            | CanonicalEvent::Axis { player, .. }
            | CanonicalEvent::Connected { player, .. }
            | CanonicalEvent::Disconnected { player } => *player,
        }
    }
}
