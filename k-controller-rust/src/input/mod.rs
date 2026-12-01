use crate::core::canonical::CanonicalEvent;

pub trait InputBackend {
    fn drain(&mut self) -> Vec<CanonicalEvent>;
    fn wait_timeout(&mut self, timeout: std::time::Duration);
    fn players(&self) -> Vec<crate::core::canonical::PlayerId>;
}

#[cfg(any(target_os = "linux", target_os = "macos"))]
mod sdl2_backend;
#[cfg(any(target_os = "linux", target_os = "macos"))]
pub use sdl2_backend::Sdl2Backend;

#[cfg(target_os = "linux")]
mod evdev_backend;
#[cfg(target_os = "linux")]
pub use evdev_backend::EvdevBackend;

#[cfg(not(any(target_os = "linux", target_os = "macos")))]
mod stub;
#[cfg(not(any(target_os = "linux", target_os = "macos")))]
pub use stub::StubInput as Sdl2Backend;
