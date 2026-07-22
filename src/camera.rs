use eframe::egui;
pub struct Camera{
    pub pan: egui::Vec2,
    pub zoom: f32
}

impl Camera {
    pub fn world_to_screen(&self, world_pos: egui::Pos2, viewport_center: egui::Pos2) -> egui::Pos2 {
        viewport_center + (world_pos.to_vec2() - self.pan) * self.zoom
    }

    pub fn screen_to_world(&self, screen_pos: egui::Pos2, viewport_center: egui::Pos2) -> egui::Pos2 {
        ((screen_pos - viewport_center) / self.zoom + self.pan).to_pos2()
    }

    pub fn zoom_at(&mut self, screen_point: egui::Pos2, viewport_center: egui::Pos2, factor: f32) {
        // keep the point under the cursor fixed while zooming
        let world_before = self.screen_to_world(screen_point, viewport_center);
        self.zoom *= factor;
        let world_after = self.screen_to_world(screen_point, viewport_center);
        self.pan += world_before.to_vec2() - world_after.to_vec2();
    }
}