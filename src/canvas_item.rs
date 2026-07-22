use eframe::egui;
use crate::camera::Camera;

pub struct CanvasItem {
    pub id: u64,
    pub texture: egui::TextureHandle,
    pub pos: egui::Pos2,      // world-space top-left
    pub size: egui::Vec2,     // world-space width/height
    pub rotation: f32,        // radians
    pub z_order: usize,
    pub selected: bool,
}

// TODO: Implement rotation system + Hit dettection
impl CanvasItem {
    /// Rotation is in radians
    pub fn new(id: u64, texture: egui::TextureHandle, pos: egui::Pos2, size: egui::Vec2, z_order: usize) -> Self {
        Self { id, texture, pos, size, rotation: 0.0, z_order, selected: false }
    }

    pub fn world_rect(&self) -> egui::Rect {
        egui::Rect::from_min_size(self.pos, self.size)
    }

    pub fn contains_world(&self, world_pos: egui::Pos2) -> bool {
        self.world_rect().contains(world_pos)
    }

    pub fn draw(&self, ui: &egui::Ui, camera: &Camera, viewport_center: egui::Pos2) {
        let world_rect = self.world_rect();
        let screen_rect = egui::Rect::from_two_pos(
            camera.world_to_screen(world_rect.min, viewport_center),
            camera.world_to_screen(world_rect.max, viewport_center),
        );

        egui::Image::new(&self.texture)
            .rotate(self.rotation, egui::Vec2::splat(0.5))
            .paint_at(ui, screen_rect);

        if self.selected {
            ui.painter().rect_stroke(
                screen_rect,
                8.0,
                egui::Stroke::new(2.0, egui::Color32::from_rgb(255, 200, 0)),
                egui::StrokeKind::Middle,
            );
        }
    }
}
