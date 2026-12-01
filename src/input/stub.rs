use super::InputBackend;
use crate::core::canonical::{CanonicalEvent, PlayerId};
use std::time::Duration;

pub struct StubInput;

impl InputBackend for StubInput {
    fn drain(&mut self) -> Vec<CanonicalEvent> { Vec::new() }
    fn wait_timeout(&mut self, _: Duration) {}
    fn players(&self) -> Vec<PlayerId> { Vec::new() }
}
