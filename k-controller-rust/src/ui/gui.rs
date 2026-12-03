use egui::{CentralPanel, Context, Response, TextEdit};
use eframe::App;

struct KControllerGUI {
    profile_name: String,
}

impl App for KControllerGUI {
    fn update(&mut self, ctx: &Context, _frame: &mut eframe::Frame) {
        CentralPanel::default().show(ctx, |ui| {
            ui.heading("K-Controller GUI");

            ui.label("Profile Name:");
            TextEdit::singleline(&mut self.profile_name).hint_text("Enter profile name").ui(ui);

            if ui.button("Load Profile").clicked() {
                // Load the selected profile
            }

            if ui.button("Save Profile").clicked() {
                // Save the current profile
            }
        });
    }
}

fn main() -> Result<(), eframe::Error> {
    let options = eframe::NativeOptions::default();
    eframe::run_native(
        "K-Controller GUI",
        options,
        Box::new(|_cc| Box::new(KControllerGUI { profile_name: String::new() })),
    )
}
