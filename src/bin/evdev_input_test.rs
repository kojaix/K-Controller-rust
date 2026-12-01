#[path = "../core/mod.rs"]
mod core;

#[path = "../input/mod.rs"]
mod input;

use input::{EvdevBackend, InputBackend};
use std::time::Duration;

fn main() {
    let mut backend = match EvdevBackend::new() {
        Ok(backend) => backend,
        Err(error) => {
            eprintln!("Erro ao iniciar evdev: {error}");
            return;
        }
    };

    println!("\nControles reconhecidos:");
    for player in backend.players() {
        println!("Joystick {}", player.0);
    }

    println!("\nMovimente os controles. Ctrl+C para sair.\n");

    loop {
        for event in backend.drain() {
            println!("{event:?}");
        }

        backend.wait_timeout(Duration::from_millis(4));
    }
}
