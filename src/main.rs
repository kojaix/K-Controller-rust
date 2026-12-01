mod core;
mod input;
mod output;

use clap::{Parser, Subcommand};
use core::canonical::{Button, PlayerId};
use core::profile::ProfileManager;
use core::remapper::Remapper;
use input::{InputBackend, Sdl2Backend};
use output::{Identity, PlatformOutput, VirtualOutput};
use std::collections::HashMap;
use std::path::PathBuf;
use std::time::Duration;
fn create_output(
    identity: Identity,
    player: PlayerId,
) -> Result<PlatformOutput, output::OutputError> {
    #[cfg(target_os = "linux")]
    {
        output::linux::LinuxOutput::new_with_suffix(
            identity,
            &format!(" (P{})", player.0),
        )
    }

    #[cfg(not(target_os = "linux"))]
    {
        let _ = player;
        PlatformOutput::new(identity)
    }
}

#[derive(Parser)]
#[command(name = "k-controller")]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    List,
    Demo {
        #[arg(long, default_value = "sdl_universal")]
        identity: String,
    },
    Idle {
        #[arg(long, default_value = "sdl_universal")]
        identity: String,
    },
Run {
    #[arg(long)]
    identity: Option<String>,
    #[arg(long)]
    profiles: Option<PathBuf>,
    #[arg(long)]
    profile: Option<String>,
},

}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    env_logger::Builder::from_env(
        env_logger::Env::default().default_filter_or("info"),
    ).init();

    let cli = Cli::parse();

        match cli.command {
            Command::List => list_devices(),
            Command::Demo { identity } => demo(&identity)?,
            Command::Idle { identity } => idle(&identity)?,
            Command::Run { identity, profiles, profile } => {
                run(identity.as_deref(), profiles, profile)?
            },
        }
        Ok(())
    }

fn list_devices() {
    #[cfg(target_os = "linux")]
    {
        use std::fs;
        println!("Dispositivos de input (/dev/input/event*):\n");
        let mut found = false;
        for entry in fs::read_dir("/dev/input").into_iter().flatten().flatten() {
            let path = entry.path();
            if !path.file_name().and_then(|s| s.to_str())
                .map(|s| s.starts_with("event"))
                .unwrap_or(false) {
                continue;
            }
            found = true;
            let name = device_name(&path).unwrap_or_else(|| "?".into());
            println!("  {:<24} {}", path.display(), name);
        }
        if !found {
            println!("  (nenhum dispositivo encontrado)");
        }
    }
    #[cfg(not(target_os = "linux"))]
    println!("`list` só no Linux.");
}

#[cfg(target_os = "linux")]
fn device_name(path: &std::path::Path) -> Option<String> {
    let event = path.file_name()?.to_str()?;
    let sys = format!("/sys/class/input/{event}/device/name");
    std::fs::read_to_string(sys).ok().map(|s| s.trim().to_string())
}

fn demo(identity_str: &str) -> Result<(), Box<dyn std::error::Error>> {
    let identity = Identity::from_str(identity_str)
        .ok_or_else(|| format!("identidade inválida: {identity_str}"))?;

    let mut out = PlatformOutput::new(identity)?;
    println!("Demo...\n");
    for (label, button) in [
        ("A", Button::A), ("B", Button::B), ("X", Button::X), ("Y", Button::Y),
        ("L1", Button::L1), ("R1", Button::R1), ("L2", Button::L2), ("R2", Button::R2),
        ("L3", Button::L3), ("R3", Button::R3),
        ("SELECT", Button::Select), ("START", Button::Start), ("HOME", Button::Home),
    ] {
        println!("  -> {label}");
        out.press(button, true); out.flush()?;
        std::thread::sleep(Duration::from_millis(300));
        out.press(button, false); out.flush()?;
        std::thread::sleep(Duration::from_millis(150));
    }
    println!("\nDemo concluída.");
    Ok(())
}

fn idle(identity_str: &str) -> Result<(), Box<dyn std::error::Error>> {
    let identity = Identity::from_str(identity_str)
        .ok_or_else(|| format!("identidade inválida: {identity_str}"))?;
    let mut out = PlatformOutput::new(identity)?;
    println!("Ocioso. Ctrl+C para sair.");
    loop {
        out.flush()?;
        std::thread::sleep(Duration::from_millis(100));
    }
}

fn run(
    identity_str: Option<&str>,
    profiles: Option<PathBuf>,
    profile: Option<String>,
) -> Result<(), Box<dyn std::error::Error>> {


    // Carrega perfis
    let profiles_dir = profiles.unwrap_or_else(|| PathBuf::from("profiles"));
    let mut manager = ProfileManager::new(&profiles_dir);
    let errors = manager.load();
    for (p, e) in &errors {
        eprintln!("Aviso: falha ao carregar {p:?}: {e}");
    }
    let active_id = profile.unwrap_or_else(|| manager.active().to_string());
    if !manager.set_active(&active_id) {
        return Err(format!("perfil desconhecido: {active_id}").into());
    }

    println!("Perfil ativo: {active_id}");
// Resolve a identidade: prioridade para --identity;
// caso contrário, utiliza a identidade definida no perfil.
let active_profile = manager.profiles()
    .get(&active_id)
    .ok_or_else(|| format!("perfil não encontrado: {active_id}"))?;

let identity_name = identity_str.unwrap_or(&active_profile.device_profile);

let identity = Identity::from_str(identity_name)
    .ok_or_else(|| format!("identidade inválida: {identity_name}"))?;

println!("Identidade virtual: {identity_name}");

    // Entrada SDL2
    let mut input = Sdl2Backend::new().map_err(|e| format!("SDL2: {e}"))?;
    println!("Controles conectados: {:?}", input.players());


// Saída virtual: um por jogador conectado
let mut outputs: HashMap<PlayerId, PlatformOutput> = HashMap::new();

for player in input.players() {
    match create_output(identity, player) {
        Ok(out) => {
            println!("Virtual criado para {player}");
            outputs.insert(player, out);
        }
        Err(e) => {
            eprintln!("Falha ao criar virtual para {player}: {e}");
        }
    }
}

    let remapper = Remapper::new();

    println!("Rodando. Ctrl+C para sair.\n");

loop {
    let events = input.drain();

    for ev in &events {
        match ev {
            core::canonical::CanonicalEvent::Connected { player, .. } => {
                let player = *player;
                println!("Novo jogador: {player}");

                if !outputs.contains_key(&player) {
                    match create_output(identity, player) {
                        Ok(out) => {
                            println!("Virtual criado para {player}");
                            outputs.insert(player, out);
                        }
                        Err(e) => {
                            eprintln!("Falha ao criar virtual para {player}: {e}");
                        }
                    }
                }
            }

            core::canonical::CanonicalEvent::Disconnected { player } => {
                let player = *player;
                println!("Jogador removido: {player}");

                if let Some(mut out) = outputs.remove(&player) {
                    if let Err(e) = out.reset() {
                        eprintln!("Falha ao resetar virtual de {player}: {e}");
                    }
                }
            }

            core::canonical::CanonicalEvent::Button {
                player,
                button,
                pressed,
            } => {
                let player_str = player.as_str();
                let profile = manager.profiles().get(&active_id).unwrap();

                if let Some(out) = outputs.get_mut(player) {
                    let mapped =
                        remapper.map_button(profile, &player_str, *button);
                    out.press(mapped, *pressed);
                }
            }

            core::canonical::CanonicalEvent::Axis {
                player,
                axis,
                value,
            } => {
                let player_str = player.as_str();
                let profile = manager.profiles().get(&active_id).unwrap();

                if let Some(out) = outputs.get_mut(player) {
                    let (mapped_axis, mapped_val) =
                        remapper.map_axis(profile, &player_str, *axis, *value);
                    out.axis(mapped_axis, mapped_val);
                }
            }
        }
    }

    for out in outputs.values_mut() {
        out.flush()?;
    }

    input.wait_timeout(Duration::from_millis(4));
}
}
