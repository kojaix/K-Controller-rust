#[path = "../core/mod.rs"]
mod core;

#[path = "../output/mod.rs"]
mod output;

use core::canonical::Button;
use output::linux::LinuxOutput;
use output::{Identity, VirtualOutput};
use std::io::{self, Write};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut device = LinuxOutput::new(Identity::Xbox)?;

    println!("\nControle virtual criado: K-Controller Xbox 360");
    println!("Deixe o Gamepad Tester aberto para acompanhar.");
    println!("\nComandos:");
    println!("1 - Pressionar L2");
    println!("2 - Soltar L2");
    println!("3 - Pressionar R2");
    println!("4 - Soltar R2");
    println!("q - Encerrar teste");

    loop {
        print!("\nComando: ");
        io::stdout().flush()?;

        let mut input = String::new();
        io::stdin().read_line(&mut input)?;

        match input.trim() {
            "1" => {
                device.press(Button::L2, true);
                device.flush()?;
                println!("L2 pressionado");
            }
            "2" => {
                device.press(Button::L2, false);
                device.flush()?;
                println!("L2 solto");
            }
            "3" => {
                device.press(Button::R2, true);
                device.flush()?;
                println!("R2 pressionado");
            }
            "4" => {
                device.press(Button::R2, false);
                device.flush()?;
                println!("R2 solto");
            }
            "q" | "Q" => {
                device.reset()?;
                println!("Teste encerrado.");
                break;
            }
            _ => println!("Comando inválido."),
        }
    }

    Ok(())
}
