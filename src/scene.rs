use eframe::egui;
use crate::camera::Camera;
use crate::canvas_item::CanvasItem;

#[derive(Default)]
pub struct Scene {
    items: Vec<CanvasItem>,
    next_id: u64,
}

impl Scene {
    pub fn add_image(&mut self, texture: egui::TextureHandle, pos: egui::Pos2, size: egui::Vec2) -> u64 {
        let id = self.next_id;
        self.next_id += 1;
        let z_order = self.items.len();
        self.items.push(CanvasItem::new(id, texture, pos, size, z_order));
        id
    }

    pub fn get(&self, id: u64) -> Option<&CanvasItem> {
        self.items.iter().find(|it| it.id == id)
    }

    pub fn get_mut(&mut self, id: u64) -> Option<&mut CanvasItem> {
        self.items.iter_mut().find(|it| it.id == id)
    }

    pub fn bring_to_front(&mut self, id: u64) {
        let max_z = self.items.iter().map(|it| it.z_order).max().unwrap_or(0);
        if let Some(item) = self.get_mut(id) {
            item.z_order = max_z + 1;
        }
    }

    pub fn send_to_back(&mut self, id: u64) {
        let min_z = self.items.iter().map(|it| it.z_order).min().unwrap_or(0);
        if let Some(item) = self.get_mut(id) {
            item.z_order = min_z.saturating_sub(1);
        }
    }

    pub fn remove(&mut self, id: u64) {
        self.items.retain(|it| it.id != id);
    }

    pub fn selected_ids(&self) -> Vec<u64> {
        self.items.iter().filter(|it| it.selected).map(|it| it.id).collect()
    }

    pub fn select_only(&mut self, id: u64) {
        for it in &mut self.items {
            it.selected = it.id == id;
        }
    }

    pub fn deselect_all(&mut self) {
        for it in &mut self.items {
            it.selected = false;
        }
    }

    /// Selecciona todos los items cuyo world_rect intersecte el rect dado (rubber-band).
    pub fn select_in_rect(&mut self, world_rect: egui::Rect) {
        for it in &mut self.items {
            it.selected = world_rect.intersects(it.world_rect());
        }
    }

    /// Hit-test: devuelve el id del item más "arriba" (mayor z_order) que contiene el punto.
    pub fn point_in_item(&self, world_pos: egui::Pos2) -> Option<u64> {
        self.items
            .iter()
            .filter(|it| it.contains_world(world_pos))
            .max_by_key(|it| it.z_order)
            .map(|it| it.id)
    }

    /// Handle de resize (si hay alguno) bajo `world_pos`, solo entre los items seleccionados.
    pub fn handle_at(&self, world_pos: egui::Pos2, threshold: f32) -> Option<(u64, ResizeHandle)> {
        self.items
            .iter()
            .filter(|it| it.selected)
            .find_map(|it| it.edge_handle_at(world_pos, threshold).map(|handle| (it.id, handle)))
    }

    /// Dibuja todos los items en orden de z_order (no decide nada de interacción).
    pub fn draw(&self, ui: &egui::Ui, camera: &Camera, viewport_center: egui::Pos2) {
        let mut ordered: Vec<&CanvasItem> = self.items.iter().collect();
        ordered.sort_by_key(|it| it.z_order);
        for item in ordered {
            item.draw(ui, camera, viewport_center);
        }
    }
}

pub enum InteractionState {
    Idle,
    Panning { last_screen_pos: egui::Pos2 },
    DraggingItem { id: u64, grab_offset: egui::Vec2 },
    ResizingItem { id: u64, handle: ResizeHandle },
    RotatingItem { id: u64, start_angle: f32 },
    RubberBandSelecting { start_world: egui::Pos2 },
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ResizeHandle {
    TopLeft, TopRight, BottomLeft, BottomRight,
    Top, Bottom, Left, Right,
}
