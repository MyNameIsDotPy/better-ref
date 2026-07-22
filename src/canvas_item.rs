use eframe::egui;

pub struct CanvasItem {
    id: u64,
    texture: egui::TextureHandle,
    pos: egui::Vec2,      // world-space top-left
    size: egui::Vec2,     // world-space width/height
    rotation: f32,        // radians
    z_order: usize,
    selected: bool,
}