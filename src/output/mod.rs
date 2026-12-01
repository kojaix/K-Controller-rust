use crate::core::canonical::{Axis, Button};
use thiserror::Error;

/// Interface comum para qualquer backend de saída (Linux, macOS, futuro Windows).
pub trait VirtualOutput: Send {
    fn press(&mut self, button: Button, pressed: bool);
    fn axis(&mut self, axis: Axis, value: i32);
    fn flush(&mut self) -> Result<(), OutputError>;

    fn reset(&mut self) -> Result<(), OutputError> {
        for button in Button::ALL {
            self.press(button, false);
        }

        for axis in Axis::ALL {
            self.axis(axis, 0);
        }

        self.flush()
    }
}

/// Identidade do dispositivo virtual.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Identity {
    Xbox,
    PlayStation,
    Switch,
    SdlUniversal,
    DualSense,
}

impl Identity {
    pub fn from_str(s: &str) -> Option<Self> {
        Some(match s {
            "xbox" => Identity::Xbox,
            "playstation" => Identity::PlayStation,
            "switch" => Identity::Switch,
            "sdl_universal" => Identity::SdlUniversal,
            "dualsense" => Identity::DualSense,
            _ => return None,
        })
    }

    /// (nome, vendor, product, version)
        /// (nome, vendor, product, version)
    pub fn info(&self) -> (&'static str, u16, u16, u16) {
        match self {
            Identity::Xbox => ("K-Controller Xbox 360", 0x045e, 0x028e, 0x0110),
            Identity::PlayStation => ("K-Controller DualShock 4", 0x054c, 0x05c4, 0x0100),
            Identity::Switch => ("K-Controller Nintendo Switch Pro", 0x057e, 0x2009, 0x0001),
            Identity::SdlUniversal => ("K-Controller SDL Universal", 0x045e, 0x028e, 0x0114),
            Identity::DualSense => ("K-Controller DualSense", 0x054c, 0x0ce6, 0x0100),
        }
    }

}

#[derive(Debug, Error)]
pub enum OutputError {
    #[error("falha de I/O: {0}")]
    Io(#[from] std::io::Error),
    #[error("plataforma não suportada: {0}")]
    Unsupported(&'static str),
    #[error("dispositivo não criado")]
    NotCreated,
}

#[cfg(target_os = "linux")]
pub mod linux;
#[cfg(target_os = "linux")]
pub use linux::LinuxOutput as PlatformOutput;

#[cfg(not(target_os = "linux"))]
mod stub;
#[cfg(not(target_os = "linux"))]
pub use stub::StubOutput as PlatformOutput;
