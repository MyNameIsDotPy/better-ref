mod camera;
mod canvas_item;
mod scene;

use eframe::egui;

fn main() -> eframe::Result<()> {
    let native_options = eframe::NativeOptions::default();
    eframe::run_native(
        "BasicWindow",
        native_options,
        Box::new(|cc| Ok(Box::new(MainApp::new(cc)))),
    )
}

#[derive(Default)]
struct MainApp;

impl MainApp {
    fn new(_cc: &eframe::CreationContext<'_>) -> Self {
        Self::default()
    }
}

impl eframe::App for MainApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show_inside(ui, |ui| {
            let response = ui.allocate_response(ui.available_size(), egui::Sense::click_and_drag());

            let modifiers = ui.ctx().input(|i| i.modifiers);
            let space_held = ui.ctx().input(|i| i.key_down(egui::Key::Space));
            let scroll_delta = ui.ctx().input(|i| i.smooth_scroll_delta.y);

            if response.drag_started() {
                println!("drag started at {:?}", response.interact_pointer_pos());
            }
            if response.dragged() {
                println!("dragging, delta = {:?}", response.drag_delta());
            }
            if response.drag_stopped() {
                println!("drag stopped");
            }
            if scroll_delta != 0.0 {
                println!("scroll delta = {scroll_delta}");
            }
            if space_held {
                println!("space held");
            }
            if modifiers.command {
                println!("command/ctrl held");
            }

            ui.centered_and_justified(|ui| {
                ui.heading("Hello World");
            });
        });

        ui.ctx().request_repaint();
    }
}
