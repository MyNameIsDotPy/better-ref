mod camera;
mod canvas_item;
mod scene;

// Import necessary libraries
use eframe::egui;
use crate::camera::Camera;
use crate::scene::{InteractionState, Scene};

fn main() -> eframe::Result<()>{
    // Native options configures the OS window, InitialSize, whether it's resizable, transparency, always on top, decorations, etc
    let native_options = eframe::NativeOptions::default();
    // Entry point of the library, starts the event loop
    // Third argument is a closure that builds the app, receives a CC: Creation Context,
    // it gives access to egui::Context for setup (Loading fonts, custom styling, restoring persisted state)
    eframe::run_native(
        "BasicWindow",
        native_options,
        Box::new(|cc| Ok(Box::new(MainApp::new(cc))))
    )
}

// Empty Struct, Default auto generates a constructor

struct MainApp {
    texture: Option<egui::TextureHandle>,
    scene: Scene,
    camera: Camera,
    interaction: InteractionState
}

impl MainApp {
    // Builds default
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        Self{
            scene: Scene::default(),
            camera: Camera{ pan: egui::Vec2::ZERO, zoom: 1.0},
            interaction: InteractionState::Idle,
            texture: None
        }
    }

    fn load_texture(&mut self, ctx: &egui::Context){
        let path = "./public/images/cat.jpg";
        let image_bytes = std::fs::read(path).expect("Failed to read image");
        let dyn_img = image::load_from_memory(&image_bytes).expect("Failed to decode image");
        let rgba = dyn_img.to_rgba8();
        let size = [rgba.width() as usize, rgba.height() as usize];
        let color_image = egui::ColorImage::from_rgba_unmultiplied(size, rgba.as_flat_samples().as_slice());

        let texture = ctx.load_texture("hardcoded_image", color_image, egui::TextureOptions::default());
        self.texture = Some(texture);
    }
}

impl eframe::App for MainApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        if self.texture.is_none() {
            let ctx = ui.ctx().clone();
            self.load_texture(&ctx);
        }

        egui::CentralPanel::default().show_inside(ui, |ui| {
            if let Some(texture) = &self.texture {
                ui.image(texture);
            }
        });
    }
}