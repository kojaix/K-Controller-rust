fn main() -> Result<(), eframe::Error> {
    let options = eframe::NativeOptions::default();
    eframe::run_native(
        "K-Controller GUI",
        options,
        Box::new(|_cc| Box::new(KControllerGUI { profile_name: String::new() })),
    )
}
