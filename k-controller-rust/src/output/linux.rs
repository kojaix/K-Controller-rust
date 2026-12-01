use super::{Identity, OutputError, VirtualOutput};
use crate::core::canonical::{Axis, Button};
use evdev::{
    uinput::{VirtualDevice, VirtualDeviceBuilder},
    AbsInfo, AbsoluteAxisCode, AttributeSet, BusType, EventType, InputEvent, KeyCode,
    UinputAbsSetup,
};
use std::collections::HashMap;

pub struct LinuxOutput {
    device: Option<VirtualDevice>,
    identity: Identity,
    button_codes: HashMap<Button, KeyCode>,
    axis_codes: HashMap<Axis, AbsoluteAxisCode>,
    dirty: bool,
}

impl LinuxOutput {
    pub fn new(identity: Identity) -> Result<Self, OutputError> {
        Self::new_with_suffix(identity, "")
    }

    pub fn new_with_suffix(identity: Identity, suffix: &str) -> Result<Self, OutputError> {
        let (base_name, vendor, product, version) = identity.info();
        let name = format!("{base_name}{suffix}");
        let name_ref: &str = &name;

        let mut keys = AttributeSet::<KeyCode>::new();
        keys.insert(KeyCode::BTN_SOUTH);
        keys.insert(KeyCode::BTN_EAST);
        keys.insert(KeyCode::BTN_WEST);
        keys.insert(KeyCode::BTN_NORTH);
        keys.insert(KeyCode::BTN_TL);
        keys.insert(KeyCode::BTN_TR);
        keys.insert(KeyCode::BTN_TL2);
        keys.insert(KeyCode::BTN_TR2);
        keys.insert(KeyCode::BTN_THUMBL);
        keys.insert(KeyCode::BTN_THUMBR);
        keys.insert(KeyCode::BTN_SELECT);
        keys.insert(KeyCode::BTN_START);
        keys.insert(KeyCode::BTN_MODE);

        let stick_info = || AbsInfo::new(0, -32768, 32767, 16, 128, 0);
        let trigger_info = || AbsInfo::new(0, 0, 255, 0, 0, 0);
        let dpad_info = || AbsInfo::new(0, -1, 1, 0, 0, 0);

        let device = VirtualDeviceBuilder::new()
            .map_err(OutputError::Io)?
            .name(name_ref)
            .input_id(evdev::InputId::new(BusType::BUS_USB, vendor, product, version))
            .with_keys(&keys)
            .map_err(OutputError::Io)?
            .with_absolute_axis(&UinputAbsSetup::new(AbsoluteAxisCode::ABS_X, stick_info()))
            .map_err(OutputError::Io)?
            .with_absolute_axis(&UinputAbsSetup::new(AbsoluteAxisCode::ABS_Y, stick_info()))
            .map_err(OutputError::Io)?
            .with_absolute_axis(&UinputAbsSetup::new(AbsoluteAxisCode::ABS_RX, stick_info()))
            .map_err(OutputError::Io)?
            .with_absolute_axis(&UinputAbsSetup::new(AbsoluteAxisCode::ABS_RY, stick_info()))
            .map_err(OutputError::Io)?
            .with_absolute_axis(&UinputAbsSetup::new(AbsoluteAxisCode::ABS_Z, trigger_info()))
            .map_err(OutputError::Io)?
            .with_absolute_axis(&UinputAbsSetup::new(AbsoluteAxisCode::ABS_RZ, trigger_info()))
            .map_err(OutputError::Io)?
            .with_absolute_axis(&UinputAbsSetup::new(AbsoluteAxisCode::ABS_HAT0X, dpad_info()))
            .map_err(OutputError::Io)?
            .with_absolute_axis(&UinputAbsSetup::new(AbsoluteAxisCode::ABS_HAT0Y, dpad_info()))
            .map_err(OutputError::Io)?
            .build()
            .map_err(OutputError::Io)?;

        let mut button_codes = HashMap::new();
        button_codes.insert(Button::A, KeyCode::BTN_SOUTH);
        button_codes.insert(Button::B, KeyCode::BTN_EAST);
        button_codes.insert(Button::X, KeyCode::BTN_WEST);
        button_codes.insert(Button::Y, KeyCode::BTN_NORTH);
        button_codes.insert(Button::L1, KeyCode::BTN_TL);
        button_codes.insert(Button::R1, KeyCode::BTN_TR);
        button_codes.insert(Button::L2, KeyCode::BTN_TL2);
        button_codes.insert(Button::R2, KeyCode::BTN_TR2);
        button_codes.insert(Button::L3, KeyCode::BTN_THUMBL);
        button_codes.insert(Button::R3, KeyCode::BTN_THUMBR);
        button_codes.insert(Button::Select, KeyCode::BTN_SELECT);
        button_codes.insert(Button::Start, KeyCode::BTN_START);
        button_codes.insert(Button::Home, KeyCode::BTN_MODE);

        let mut axis_codes = HashMap::new();
        axis_codes.insert(Axis::LeftStickX, AbsoluteAxisCode::ABS_X);
        axis_codes.insert(Axis::LeftStickY, AbsoluteAxisCode::ABS_Y);
        axis_codes.insert(Axis::RightStickX, AbsoluteAxisCode::ABS_RX);
        axis_codes.insert(Axis::RightStickY, AbsoluteAxisCode::ABS_RY);
        axis_codes.insert(Axis::LeftTrigger, AbsoluteAxisCode::ABS_Z);
        axis_codes.insert(Axis::RightTrigger, AbsoluteAxisCode::ABS_RZ);
        axis_codes.insert(Axis::DpadX, AbsoluteAxisCode::ABS_HAT0X);
        axis_codes.insert(Axis::DpadY, AbsoluteAxisCode::ABS_HAT0Y);

        log::info!("VirtualGamepad criado → {name} (0x{vendor:04x}:0x{product:04x})");

        Ok(Self { device: Some(device), identity, button_codes, axis_codes, dirty: false })
    }

    pub fn identity(&self) -> Identity { self.identity }
}

impl VirtualOutput for LinuxOutput {
fn press(&mut self, button: Button, pressed: bool) {
    let Some(dev) = &mut self.device else { return };

    let Some(code) = self.button_codes.get(&button) else {
        return;
    };

    let value = if pressed { 1 } else { 0 };

    let mut events = vec![
        InputEvent::new(EventType::KEY.0, code.0, value),
    ];

    // Gatilhos digitais também atualizam seus respectivos eixos.
    match button {
        Button::L2 => {
            events.push(InputEvent::new(
                EventType::ABSOLUTE.0,
                AbsoluteAxisCode::ABS_Z.0,
                if pressed { 255 } else { 0 },
            ));
        }
        Button::R2 => {
            events.push(InputEvent::new(
                EventType::ABSOLUTE.0,
                AbsoluteAxisCode::ABS_RZ.0,
                if pressed { 255 } else { 0 },
            ));
        }
        _ => {}
    }

    if let Err(e) = dev.emit(&events) {
        log::warn!("emit botão {button:?} falhou: {e}");
        return;
    }

    self.dirty = true;
}

    fn axis(&mut self, axis: Axis, value: i32) {
        let Some(dev) = &mut self.device else { return };
        let Some(code) = self.axis_codes.get(&axis) else { return };
        let clamped = axis.range().clamp(value);
        let ev = InputEvent::new(EventType::ABSOLUTE.0, code.0, clamped);
        if let Err(e) = dev.emit(&[ev]) {
            log::warn!("emit eixo {axis:?} falhou: {e}");
            return;
        }
        self.dirty = true;
    }

    fn flush(&mut self) -> Result<(), OutputError> {
        if self.dirty {
            if let Some(dev) = &mut self.device {
                dev.emit(&[]).map_err(OutputError::Io)?;
            }
            self.dirty = false;
        }
        Ok(())
    }
}
