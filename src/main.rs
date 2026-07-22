// Import necessary libraries
use eframe::egui;
fn main() {
    // Native options configures the OS window, InitialSize, whether it's resizable, transparency, always on top, decorations, etc
    let native_options = eframe::NativeOptions::default();
    // Entry point of the library, starts the event loop
    // Third argument is a closure that builds the app, receives a CC: Creation Context,
    // it gives access to egui::Context for setup (Loading fonts, custom styling, restoring persisted state)
    eframe::run_native("BasicWindow", native_options, Box::new(|cc| Ok(Box::new(MainApp::new(cc)))));
}

// Empty Struct, Default auto generates a constructor
#[derive(Default)]
struct MainApp {}

impl MainApp {
    // Builds default
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        Self::default()
    }
}

impl eframe::App for MainApp {
    fn ui(&mut self, ui: &mut egui::Ui, frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ui, |ui| {
            ui.heading("Hello World!");
        });
    }
}