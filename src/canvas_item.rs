use eframe::egui;
use crate::camera::Camera;
use crate::scene::ResizeHandle;

const MIN_ITEM_SIZE: f32 = 10.0;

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

    /// Handle de resize (si hay alguno) bajo `world_pos`, con `threshold` (en world-space)
    /// como margen de tolerancia alrededor del borde.
    pub fn edge_handle_at(&self, world_pos: egui::Pos2, threshold: f32) -> Option<ResizeHandle> {
        let rect = self.world_rect();
        if !rect.expand(threshold).contains(world_pos) {
            return None;
        }

        let near_left = (world_pos.x - rect.left()).abs() <= threshold;
        let near_right = (world_pos.x - rect.right()).abs() <= threshold;
        let near_top = (world_pos.y - rect.top()).abs() <= threshold;
        let near_bottom = (world_pos.y - rect.bottom()).abs() <= threshold;

        match (near_left, near_right, near_top, near_bottom) {
            (true, _, true, _) => Some(ResizeHandle::TopLeft),
            (_, true, true, _) => Some(ResizeHandle::TopRight),
            (true, _, _, true) => Some(ResizeHandle::BottomLeft),
            (_, true, _, true) => Some(ResizeHandle::BottomRight),
            (true, false, false, false) => Some(ResizeHandle::Left),
            (false, true, false, false) => Some(ResizeHandle::Right),
            (false, false, true, false) => Some(ResizeHandle::Top),
            (false, false, false, true) => Some(ResizeHandle::Bottom),
            _ => None,
        }
    }

    /// Redimensiona arrastrando `handle` hasta `world_pos`, manteniendo fijo el lado/esquina
    /// opuesta. Clampea cada eje afectado a `MIN_ITEM_SIZE` en vez de dejar que el rect se invierta.
    pub fn resize_to(&mut self, handle: ResizeHandle, world_pos: egui::Pos2) {
        let rect = self.world_rect();
        let mut min = rect.min;
        let mut max = rect.max;

        let affects_left = matches!(handle, ResizeHandle::TopLeft | ResizeHandle::BottomLeft | ResizeHandle::Left);
        let affects_right = matches!(handle, ResizeHandle::TopRight | ResizeHandle::BottomRight | ResizeHandle::Right);
        let affects_top = matches!(handle, ResizeHandle::TopLeft | ResizeHandle::TopRight | ResizeHandle::Top);
        let affects_bottom = matches!(handle, ResizeHandle::BottomLeft | ResizeHandle::BottomRight | ResizeHandle::Bottom);

        if affects_left {
            min.x = world_pos.x.min(max.x - MIN_ITEM_SIZE);
        }
        if affects_right {
            max.x = world_pos.x.max(min.x + MIN_ITEM_SIZE);
        }
        if affects_top {
            min.y = world_pos.y.min(max.y - MIN_ITEM_SIZE);
        }
        if affects_bottom {
            max.y = world_pos.y.max(min.y + MIN_ITEM_SIZE);
        }

        self.pos = min;
        self.size = max - min;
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
