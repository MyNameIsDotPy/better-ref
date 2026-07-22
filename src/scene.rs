use eframe::wgpu::naga::Handle;
use crate::canvas_item;
use canvas_item::CanvasItem;

#[derive(Default)]
pub struct Scene {
    items: Vec<CanvasItem>,
    next_id: u64,
}

impl Scene {
    fn add_image(&mut self, texture: egui::TextureHandle, pos: egui::Vec2, size: egui::Vec2) { /* ... */ }
    fn bring_to_front(&mut self, id: u64) { /* ... */ }
    fn send_to_back(&mut self, id: u64) { /* ... */ }
    fn remove(&mut self, id: u64) { /* ... */ }
    fn selected_ids(&self) -> Vec<u64> { Vec::new() }
}

pub enum InteractionState {
    Idle,
    Panning { last_sceen_pos: egui::Pos2},
    DraggingItem { id: u64, grab_offset: egui::Vec2 },
    ResizingItem { id: u64, handle: ResizeHandle },
    RotatingItem { id: u64, start_angle: f32 },
    RubberBandSelecting {start_world: egui::Pos2},
}

pub enum ResizeHandle {
    TopLeft, TopRight, BottomLeft, BottomRight,
    Top, Bottom, Left, Right,
}