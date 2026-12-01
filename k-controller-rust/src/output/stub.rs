use super::{Identity, OutputError, VirtualOutput};
use crate::core::canonical::{Axis, Button};

pub struct StubOutput;

impl StubOutput {
    pub fn new(_identity: Identity) -> Result<Self, OutputError> {
        Err(OutputError::Unsupported("plataforma sem backend de saída"))
    }
}

impl VirtualOutput for StubOutput {
    fn press(&mut self, _: Button, _: bool) {}
    fn axis(&mut self, _: Axis, _: i32) {}
    fn flush(&mut self) -> Result<(), OutputError> { Ok(()) }
}
