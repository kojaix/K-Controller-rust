use super::InputBackend;
use crate::core::canonical::{Axis, Button, CanonicalEvent, PlayerId};
use sdl2::controller::{Axis as SdlAxis, Button as SdlButton, GameController};
use sdl2::event::Event;
use sdl2::GameControllerSubsystem;
use std::collections::HashMap;
use std::time::Duration;

pub struct Sdl2Backend {
    sdl: sdl2::Sdl,
    _joystick_subsystem: sdl2::JoystickSubsystem,
    subsystem: GameControllerSubsystem,
    controllers: HashMap<PlayerId, GameController>,
    event_pump: sdl2::EventPump,
    dpad_state: HashMap<PlayerId, DpadState>,
}

#[derive(Default)]
struct DpadState {
    up: bool,
    down: bool,
    left: bool,
    right: bool,
}

impl Sdl2Backend {
    pub fn new() -> Result<Self, String> {
        let sdl = sdl2::init()?;
        let joystick_subsystem = sdl.joystick()?;
        joystick_subsystem.set_event_state(true);
        let subsystem = sdl.game_controller()?;
        let event_pump = sdl.event_pump()?;

        let mut controllers = HashMap::new();
        let n = subsystem.num_joysticks().unwrap_or(0);
        let mut player_num: u8 = 1;
        for i in 0..n {
            if !subsystem.is_game_controller(i) {
                continue;
            }
            match subsystem.open(i) {
                Ok(c) => {
                    if c.name().starts_with("K-Controller") {
                        println!("Ignorando virtual gamepad: {}", c.name());
                        continue;
                    }
                    let player = PlayerId(player_num);
                    println!("Conectado: {} (Joystick {})", c.name(), player_num);
                    controllers.insert(player, c);
                    player_num += 1;
                    if player_num > 4 { break; }
                }
                Err(e) => eprintln!("Falha ao abrir joystick {i}: {e}"),
            }
        }

        Ok(Self {
            sdl,
            _joystick_subsystem: joystick_subsystem,
            subsystem,
            controllers,
            event_pump,
            dpad_state: HashMap::new(),
        })
    }

    /// Rumble: chame quando o remapper decidir vibrar.
    pub fn rumble(&mut self, player: PlayerId, low: u16, high: u16, duration_ms: u32) {
        if let Some(c) = self.controllers.get_mut(&player) {
            let _ = c.set_rumble(low, high, duration_ms);
        }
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

impl InputBackend for Sdl2Backend {
    fn drain(&mut self) -> Vec<CanonicalEvent> {
        let mut out = Vec::new();

        // Coleta primeiro (evita borrow conflitante com self.dpad_axes)
        let events: Vec<Event> = self.event_pump.poll_iter().collect();

        for ev in events {
            match ev {
                Event::ControllerButtonDown { button, which, .. } => {
                    let player = player_from_which(&self.controllers, which);
                    let Some(player) = player else { continue };

                    if let Some(dpad) = dpad_button(button) {
                        let st = self.dpad_state.entry(player).or_default();
                        match dpad {
                            DpadDir::Up => st.up = true,
                            DpadDir::Down => st.down = true,
                            DpadDir::Left => st.left = true,
                            DpadDir::Right => st.right = true,
                        }
                        let (x, y) = self.dpad_axes(player);
                        out.push(CanonicalEvent::Axis { player, axis: Axis::DpadX, value: x });
                        out.push(CanonicalEvent::Axis { player, axis: Axis::DpadY, value: y });
                        continue;
                    }

                    if let Some(mapped_button) = map_button(button) {
                        out.push(CanonicalEvent::Button {
                            player,
                            button: mapped_button,
                            pressed: true,
                        });
                    }
                }
                Event::ControllerButtonUp { button, which, .. } => {
                    let player = player_from_which(&self.controllers, which);
                    let Some(player) = player else { continue };

                    if let Some(dpad) = dpad_button(button) {
                        let st = self.dpad_state.entry(player).or_default();
                        match dpad {
                            DpadDir::Up => st.up = false,
                            DpadDir::Down => st.down = false,
                            DpadDir::Left => st.left = false,
                            DpadDir::Right => st.right = false,
                        }
                        let (x, y) = self.dpad_axes(player);
                        out.push(CanonicalEvent::Axis { player, axis: Axis::DpadX, value: x });
                        out.push(CanonicalEvent::Axis { player, axis: Axis::DpadY, value: y });
                        continue;
                    }

                    if let Some(mapped_button) = map_button(button) {
                        out.push(CanonicalEvent::Button {
                            player,
                            button: mapped_button,
                            pressed: false,
                        });
                    }
                }
                Event::ControllerAxisMotion { axis, value, which, .. } => {
                    let player = player_from_which(&self.controllers, which);
                    let Some(player) = player else { continue };
                    let (canon_axis, canon_value) = map_axis(axis, value);
                    out.push(CanonicalEvent::Axis { player, axis: canon_axis, value: canon_value });
                }
Event::JoyButtonDown { which, button_idx, .. } => {
    let player = player_from_which(&self.controllers, which);
    let Some(player) = player else { continue };

    let is_shanwan = self.controllers
        .get(&player)
        .map(|c| c.name() == "GameSir G3w")
        .unwrap_or(false);

    if !is_shanwan {
        continue;
    }

    let button = match button_idx {
        8 => Some(Button::L2),
        9 => Some(Button::R2),
        12 => Some(Button::Home),
        _ => None,
    };

    if let Some(button) = button {
        out.push(CanonicalEvent::Button {
            player,
            button,
            pressed: true,
        });
    }
}

Event::JoyButtonUp { which, button_idx, .. } => {
    let player = player_from_which(&self.controllers, which);
    let Some(player) = player else { continue };

    let is_shanwan = self.controllers
        .get(&player)
        .map(|c| c.name() == "GameSir G3w")
        .unwrap_or(false);

    if !is_shanwan {
        continue;
    }

    let button = match button_idx {
        8 => Some(Button::L2),
        9 => Some(Button::R2),
        12 => Some(Button::Home),
        _ => None,
    };

    if let Some(button) = button {
        out.push(CanonicalEvent::Button {
            player,
            button,
            pressed: false,
        });
    }
}

Event::ControllerDeviceAdded { which, .. } => {
    if let Ok(c) = self.subsystem.open(which) {
        if c.name().starts_with("K-Controller") {
            continue;
        }

        // Ignora eventos de conexão de controles já registrados.
        if self.controllers.values().any(|existing| {
            existing.instance_id() == c.instance_id()
        }) {
            println!(
                "Evento duplicado ignorado: {} (Instance ID {})",
                c.name(),
                c.instance_id()
            );
            continue;
        }

        if let Some(player_num) =
            (1..=4).find(|n| !self.controllers.contains_key(&PlayerId(*n)))
        {
            let player = PlayerId(player_num);
println!("Adicionado: {} (Joystick {})", c.name(), player_num);

let name = c.name();
let vendor = c.vendor_id().unwrap_or(0);
let product = c.product_id().unwrap_or(0);

self.controllers.insert(player, c);

out.push(CanonicalEvent::Connected {
    player,
    name,
    vendor,
    product,
});

        } else {
            println!("Limite de 4 controles atingido; ignorando {}", c.name());
        }
    }
}

            Event::ControllerDeviceRemoved { which, .. } => {
                if let Some(player) = player_from_which(&self.controllers, which) {
                    if let Some(c) = self.controllers.remove(&player) {
                        println!("Removido: {} (Joystick {})", c.name(), player.0);
                    }

                    self.dpad_state.remove(&player);

                    out.push(CanonicalEvent::Disconnected { player });
                }
            }
                _ => {}
            }
        }

        out
    }

    fn wait_timeout(&mut self, timeout: Duration) {
        // O SDL2 não tem wait_timeout nativo para game controller;
        // usamos sleep simples. O loop externo controla o ritmo.
        std::thread::sleep(timeout.min(Duration::from_millis(4)));
    }

    fn players(&self) -> Vec<PlayerId> {
        let mut v: Vec<_> = self.controllers.keys().copied().collect();
        v.sort();
        v
    }
}

fn player_from_which(
    controllers: &HashMap<PlayerId, GameController>,
    which: u32,
) -> Option<PlayerId> {
    // O `which` do SDL2 é o índice de instância do joystick, não o PlayerId.
    // Como abrimos na ordem, usamos uma heurística: procuramos o controller cujo
    // instance_id bate com `which`.
    controllers
        .iter()
        .find(|(_, c)| c.instance_id() == which)
        .map(|(p, _)| *p)
}

#[derive(Clone, Copy)]
enum DpadDir { Up, Down, Left, Right }

fn dpad_button(b: SdlButton) -> Option<DpadDir> {
    Some(match b {
        SdlButton::DPadUp => DpadDir::Up,
        SdlButton::DPadDown => DpadDir::Down,
        SdlButton::DPadLeft => DpadDir::Left,
        SdlButton::DPadRight => DpadDir::Right,
        _ => return None,
    })
}

fn map_button(b: SdlButton) -> Option<Button> {
    Some(match b {
        SdlButton::A => Button::A,
        SdlButton::B => Button::B,
        SdlButton::X => Button::X,
        SdlButton::Y => Button::Y,
        SdlButton::LeftShoulder => Button::L1,
        SdlButton::RightShoulder => Button::R1,
        SdlButton::LeftStick => Button::L3,
        SdlButton::RightStick => Button::R3,
        SdlButton::Start => Button::Start,
        SdlButton::Back => Button::Select,
        SdlButton::Guide => Button::Home,
        _ => return None,
    })
}

fn map_axis(a: SdlAxis, value: i16) -> (Axis, i32) {
    match a {
        SdlAxis::LeftX => (Axis::LeftStickX, value as i32),
        SdlAxis::LeftY => (Axis::LeftStickY, value as i32),
        SdlAxis::RightX => (Axis::RightStickX, value as i32),
        SdlAxis::RightY => (Axis::RightStickY, value as i32),
        SdlAxis::TriggerLeft => {
            // SDL2 entrega -32768..32767; canônico é 0..=255
            (Axis::LeftTrigger, ((value as i32 + 32768) / 257).clamp(0, 255))
        }
        SdlAxis::TriggerRight => {
            (Axis::RightTrigger, ((value as i32 + 32768) / 257).clamp(0, 255))
        }
    }
}

// Garante que o `sdl` (Sdl) não seja dropado antes dos controllers.
impl Drop for Sdl2Backend {
    fn drop(&mut self) {
        // Os controllers são dropados antes do `sdl` por ordem de campo.
    }
}
