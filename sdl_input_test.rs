#[path = "../core/mod.rs"]
mod core;

#[path = "../input/mod.rs"]
mod input;

use crate::input::{InputBackend, Sdl2Backend};
use crate::core::canonical::CanonicalEvent;
use std::time::Duration;

fn main() -> Result<(), String> {
    let mut input = Sdl2Backend::new()?;

    println!("\n=== TESTE DE ENTRADA SDL2 ===");
    println!("Controles: {:?}", input.players());
    println!("Pressione os botões e mova os analógicos.");
    println!("Ctrl+C para encerrar.\n");

    loop {
        for event in input.drain() {
            match event {
                CanonicalEvent::Button {
                    player,
                    button,
                    pressed,
                } => {
                    println!(
                        "Joystick {}: botão {:?} = {}",
                        player.0,
                        button,
                        if pressed { "PRESSIONADO" } else { "SOLTO" }
                    );
                }

                CanonicalEvent::Axis {
                    player,
                    axis,
                    value,
                } => {
                    println!(
                        "Joystick {}: eixo {:?} = {}",
                        player.0,
                        axis,
                        value
                    );
                }

                CanonicalEvent::Connected { player, .. } => {
                    println!("Conectado: {}", player);
                }

                CanonicalEvent::Disconnected { player } => {
                    println!("Desconectado: {}", player);
                }
            }
        }

        input.wait_timeout(Duration::from_millis(4));
    }
}
