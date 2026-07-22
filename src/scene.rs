use crate::canvas_item;
use canvas_item::CanvasItem;

pub struct Scene {
    items: Vec<CanvasItem>,
    next_id: u64,
}

impl Scene {
    fn add_image(&mut self, texture: egui::TextureHandle, pos: egui::Vec2, size: egui::Vec2) { /* ... */ }
    fn bring_to_front(&mut self, id: u64) { /* ... */ }
    fn send_to_back(&mut self, id: u64) { /* ... */ }
    fn remove(&mut self, id: u64) { /* ... */ }
    fn selected_ids(&self) -> Vec<u64> { /* ... */ }
}