use super::InputBackend;
use crate::core::canonical::{Axis, Button, CanonicalEvent, PlayerId};
use evdev::{
    AbsoluteAxisCode, Device, EventSummary, EventType, InputEvent, KeyCode,
};
use std::collections::HashMap;
use std::time::Duration;

pub struct EvdevBackend {
    devices: HashMap<PlayerId, Device>,
    dpad_state: HashMap<PlayerId, DpadState>,
}

#[derive(Default)]
struct DpadState {
    up: bool,
    down: bool,
    left: bool,
    right: bool,
}

impl EvdevBackend {
    pub fn new() -> Result<Self, String> {
        let mut devices = HashMap::new();
        let mut player_num: u8 = 1;

        for (_path, device) in evdev::enumerate() {
            let name = device.name().unwrap_or("?").to_string();

            if name.starts_with("K-Controller") {
                continue;
            }

            let phys = device.physical_path().unwrap_or("").to_string();
            let id = device.input_id();
            let vendor = id.vendor();
            let product = id.product();

            let caps = device.supported_events();
            if !caps.contains(EventType::KEY) || !caps.contains(EventType::ABSOLUTE) {
                continue;
            }

            let has_gamepad_buttons = device
                .supported_keys()
                .map(|k| {
                    k.contains(KeyCode::BTN_SOUTH)
                        || k.contains(KeyCode::BTN_EAST)
                        || k.contains(KeyCode::BTN_WEST)
                        || k.contains(KeyCode::BTN_NORTH)
                        || k.contains(KeyCode::BTN_TRIGGER)
                        || k.contains(KeyCode::BTN_THUMB)
                        || k.contains(KeyCode::BTN_THUMB2)
                        || k.contains(KeyCode::BTN_TOP)
                        || k.contains(KeyCode::BTN_TOP2)
                        || k.contains(KeyCode::BTN_PINKIE)
                        || k.contains(KeyCode::BTN_BASE)
                        || k.contains(KeyCode::BTN_BASE2)
                        || k.contains(KeyCode::BTN_BASE3)
                        || k.contains(KeyCode::BTN_BASE4)
                })
                .unwrap_or(false);
            if !has_gamepad_buttons {
                continue;
            }

            let has_basic_sticks = device
                .supported_absolute_axes()
                .map(|a| {
                    a.contains(AbsoluteAxisCode::ABS_X)
                        && a.contains(AbsoluteAxisCode::ABS_Y)
                })
                .unwrap_or(false);
            if !has_basic_sticks {
                continue;
            }

            let player = PlayerId(player_num);
            println!(
                "evdev: {} (phys={}) [{:04x}:{:04x}] -> Joystick {}",
                name, phys, vendor, product, player_num
            );
            devices.insert(player, device);
            player_num += 1;
            if player_num > 4 {
                break;
            }
        }

        if devices.is_empty() {
            return Err("nenhum gamepad evdev encontrado".into());
        }

        Ok(Self {
            devices,
            dpad_state: HashMap::new(),
        })
    }

    fn dpad_axes(&mut self, player: PlayerId) -> (i32, i32) {
        let st = self.dpad_state.entry(player).or_default();
        let x = match (st.left, st.right) {
            (true, false) => -1,
            (false, true) => 1,
            _ => 0,
        };
        let y = match (st.up, st.down) {
            (true, false) => -1,
            (false, true) => 1,
            _ => 0,
        };
        (x, y)
    }
}

impl InputBackend for EvdevBackend {
    fn drain(&mut self) -> Vec<CanonicalEvent> {
        let mut out = Vec::new();

        let players: Vec<PlayerId> = self.devices.keys().copied().collect();
        for player in players {
            let Some(dev) = self.devices.get_mut(&player) else { continue };

            let events: Vec<EventSummary> = match dev.fetch_events() {
                Ok(it) => it.map(|e: InputEvent| e.destructure()).collect(),
                Err(_) => continue,
            };

            for ev in events {
                match ev {
                    EventSummary::Key(_, code, value) => {
                        let pressed = value == 1;
                        if let Some(btn) = map_key(code) {
                            out.push(CanonicalEvent::Button { player, button: btn, pressed });
                            continue;
                        }
                        if let Some(dir) = dpad_dir(code) {
                            let st = self.dpad_state.entry(player).or_default();
                            match dir {
                                DpadDir::Up => st.up = pressed,
                                DpadDir::Down => st.down = pressed,
                                DpadDir::Left => st.left = pressed,
                                DpadDir::Right => st.right = pressed,
                            }
                            let (x, y) = self.dpad_axes(player);
                            out.push(CanonicalEvent::Axis { player, axis: Axis::DpadX, value: x });
                            out.push(CanonicalEvent::Axis { player, axis: Axis::DpadY, value: y });
                        }
                    }
                    EventSummary::AbsoluteAxis(_, code, value) => {
                        if let Some((axis, val)) = map_abs(code, value) {
                            out.push(CanonicalEvent::Axis { player, axis, value: val });
                        }
                    }
                    _ => {}
                }
            }
        }

        out
    }

    fn wait_timeout(&mut self, timeout: Duration) {
        std::thread::sleep(timeout.min(Duration::from_millis(4)));
    }

    fn players(&self) -> Vec<PlayerId> {
        let mut v: Vec<_> = self.devices.keys().copied().collect();
        v.sort();
        v
    }
}

#[derive(Clone, Copy)]
enum DpadDir {
    Up,
    Down,
    Left,
    Right,
}

fn dpad_dir(code: KeyCode) -> Option<DpadDir> {
    Some(match code {
        KeyCode::BTN_DPAD_UP => DpadDir::Up,
        KeyCode::BTN_DPAD_DOWN => DpadDir::Down,
        KeyCode::BTN_DPAD_LEFT => DpadDir::Left,
        KeyCode::BTN_DPAD_RIGHT => DpadDir::Right,
        _ => return None,
    })
}

fn map_key(code: KeyCode) -> Option<Button> {
    Some(match code {
        KeyCode::BTN_SOUTH => Button::A,
        KeyCode::BTN_EAST => Button::B,
        KeyCode::BTN_NORTH => Button::X,
        KeyCode::BTN_WEST => Button::Y,
        KeyCode::BTN_TL => Button::L1,
        KeyCode::BTN_TR => Button::R1,
        KeyCode::BTN_TL2 => Button::L2,
        KeyCode::BTN_TR2 => Button::R2,
        KeyCode::BTN_THUMBL => Button::L3,
        KeyCode::BTN_THUMBR => Button::R3,
        KeyCode::BTN_SELECT => Button::Select,
        KeyCode::BTN_START => Button::Start,
        KeyCode::BTN_MODE => Button::Home,
        _ => return None,
    })
}

fn map_abs(code: AbsoluteAxisCode, value: i32) -> Option<(Axis, i32)> {
    Some(match code {
        AbsoluteAxisCode::ABS_X => (Axis::LeftStickX, value),
        AbsoluteAxisCode::ABS_Y => (Axis::LeftStickY, value),
        AbsoluteAxisCode::ABS_RX => (Axis::RightStickX, value),
        AbsoluteAxisCode::ABS_RY => (Axis::RightStickY, value),
        AbsoluteAxisCode::ABS_Z => (Axis::LeftTrigger, value.clamp(0, 255)),
        AbsoluteAxisCode::ABS_RZ => (Axis::RightTrigger, value.clamp(0, 255)),
        AbsoluteAxisCode::ABS_GAS => (Axis::RightTrigger, value.clamp(0, 255)),
        AbsoluteAxisCode::ABS_BRAKE => (Axis::LeftTrigger, value.clamp(0, 255)),
        AbsoluteAxisCode::ABS_HAT0X => (Axis::DpadX, value.clamp(-1, 1)),
        AbsoluteAxisCode::ABS_HAT0Y => (Axis::DpadY, value.clamp(-1, 1)),
        _ => return None,
    })
}
