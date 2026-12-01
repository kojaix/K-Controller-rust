use sdl2::event::Event;
use std::time::Duration;

fn main() -> Result<(), String> {
    let sdl = sdl2::init()?;
    let joystick = sdl.joystick()?;
    let controllers = sdl.game_controller()?;
    let mut events = sdl.event_pump()?;

    println!("=== MONITOR SDL2 HOTPLUG ===");
    println!("Controles encontrados inicialmente: {}\n",
        joystick.num_joysticks()?);

    for i in 0..joystick.num_joysticks()? {
        if controllers.is_game_controller(i) {
            match controllers.open(i) {
                Ok(c) => println!(
                    "INICIAL: índice={i}, nome={}, instance={}, VID={:?}, PID={:?}",
                    c.name(), c.instance_id(), c.vendor_id(), c.product_id()
                ),
                Err(e) => println!("Erro ao abrir índice {i}: {e}"),
            }
        }
    }

    println!("\nAguardando eventos de conexão e desconexão.");
    println!("Ctrl+C para encerrar.\n");

    loop {
        for event in events.poll_iter() {
            match event {
                Event::ControllerDeviceAdded { timestamp, which } => {
                    println!("\nADICIONADO: timestamp={timestamp}, índice={which}");

                    match controllers.open(which) {
                        Ok(c) => println!(
                            "ABERTO: nome={}, instance={}, VID={:?}, PID={:?}",
                            c.name(), c.instance_id(), c.vendor_id(), c.product_id()
                        ),
                        Err(e) => println!("ERRO AO ABRIR: {e}"),
                    }
                }

                Event::ControllerDeviceRemoved { timestamp, which } => {
                    println!("\nREMOVIDO: timestamp={timestamp}, instance={which}");
                }

                _ => {}
            }
        }

        std::thread::sleep(Duration::from_millis(10));
    }
}
