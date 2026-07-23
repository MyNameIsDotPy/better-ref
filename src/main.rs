mod camera;
mod canvas_item;
mod scene;

use eframe::egui;
use camera::Camera;
use scene::{InteractionState, ResizeHandle, Scene};

const ZOOM_SPEED: f32 = 0.001;
const GRID_SPACING: f32 = 50.0;
const GRID_DOT_RADIUS: f32 = 1.5;
const MAX_GRID_DOTS: usize = 20_000;
const EDGE_HOVER_PX: f32 = 6.0;

fn cursor_icon_for_handle(handle: ResizeHandle) -> egui::CursorIcon {
    match handle {
        ResizeHandle::TopLeft => egui::CursorIcon::ResizeNorthWest,
        ResizeHandle::TopRight => egui::CursorIcon::ResizeNorthEast,
        ResizeHandle::BottomLeft => egui::CursorIcon::ResizeSouthWest,
        ResizeHandle::BottomRight => egui::CursorIcon::ResizeSouthEast,
        ResizeHandle::Top => egui::CursorIcon::ResizeNorth,
        ResizeHandle::Bottom => egui::CursorIcon::ResizeSouth,
        ResizeHandle::Left => egui::CursorIcon::ResizeWest,
        ResizeHandle::Right => egui::CursorIcon::ResizeEast,
    }
}

fn main() -> eframe::Result<()> {
    let native_options = eframe::NativeOptions::default();
    eframe::run_native(
        "BasicWindow",
        native_options,
        Box::new(|cc| Ok(Box::new(MainApp::new(cc)))),
    )
}

struct MainApp {
    scene: Scene,
    camera: Camera,
    interaction: InteractionState,
}

impl MainApp {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let mut scene = Scene::default();
        let texture = Self::load_texture(&cc.egui_ctx, "./public/images/cat.jpg");
        let size = texture.size_vec2();
        scene.add_image(texture, egui::Pos2::ZERO, size);

        Self {
            scene,
            camera: Camera { pan: egui::Vec2::ZERO, zoom: 1.0 },
            interaction: InteractionState::Idle,
        }
    }

    fn load_texture(ctx: &egui::Context, path: &str) -> egui::TextureHandle {
        let image_bytes = std::fs::read(path).expect("Failed to read image");
        let dyn_img = image::load_from_memory(&image_bytes).expect("Failed to decode image");
        let rgba = dyn_img.to_rgba8();
        let size = [rgba.width() as usize, rgba.height() as usize];
        let color_image = egui::ColorImage::from_rgba_unmultiplied(size, rgba.as_flat_samples().as_slice());
        ctx.load_texture("cat", color_image, egui::TextureOptions::default())
    }

    fn handle_click(&mut self, response: &egui::Response, viewport_center: egui::Pos2) {
        let Some(screen_pos) = response.interact_pointer_pos() else { return };
        let world_pos = self.camera.screen_to_world(screen_pos, viewport_center);
        match self.scene.point_in_item(world_pos) {
            Some(id) => {
                self.scene.bring_to_front(id);
                self.scene.select_only(id);
            }
            None => self.scene.deselect_all(),
        }
    }

    fn begin_interaction(&mut self, response: &egui::Response, space_held: bool, viewport_center: egui::Pos2) {
        let Some(screen_pos) = response.interact_pointer_pos() else { return };

        let pan_requested = space_held || response.drag_started_by(egui::PointerButton::Middle);
        if pan_requested {
            self.interaction = InteractionState::Panning { last_screen_pos: screen_pos };
            return;
        }

        let world_pos = self.camera.screen_to_world(screen_pos, viewport_center);
        let threshold = EDGE_HOVER_PX / self.camera.zoom;
        if let Some((id, handle)) = self.scene.handle_at(world_pos, threshold) {
            self.interaction = InteractionState::ResizingItem { id, handle };
            return;
        }

        if let Some(id) = self.scene.point_in_item(world_pos) {
            self.scene.bring_to_front(id);
            self.scene.select_only(id);
            let grab_offset = world_pos - self.scene.get(id).expect("item just found").pos;
            self.interaction = InteractionState::DraggingItem { id, grab_offset };
        } else {
            self.scene.deselect_all();
            self.interaction = InteractionState::RubberBandSelecting { start_world: world_pos };
        }
    }

    fn apply_interaction(&mut self, response: &egui::Response, viewport_center: egui::Pos2) {
        match self.interaction {
            InteractionState::Panning { last_screen_pos } => {
                if let Some(current) = response.interact_pointer_pos() {
                    let delta = current - last_screen_pos;
                    self.camera.pan -= delta / self.camera.zoom;
                    self.interaction = InteractionState::Panning { last_screen_pos: current };
                }
            }
            InteractionState::DraggingItem { id, grab_offset } => {
                if let Some(current) = response.interact_pointer_pos() {
                    let world_pos = self.camera.screen_to_world(current, viewport_center);
                    if let Some(item) = self.scene.get_mut(id) {
                        item.pos = world_pos - grab_offset;
                    }
                }
            }
            InteractionState::ResizingItem { id, handle } => {
                if let Some(current) = response.interact_pointer_pos() {
                    let world_pos = self.camera.screen_to_world(current, viewport_center);
                    if let Some(item) = self.scene.get_mut(id) {
                        item.resize_to(handle, world_pos);
                    }
                }
            }
            InteractionState::RubberBandSelecting { .. }
            | InteractionState::Idle
            | InteractionState::RotatingItem { .. } => {}
        }
    }

    fn finish_interaction(&mut self, response: &egui::Response, viewport_center: egui::Pos2) {
        if let InteractionState::RubberBandSelecting { start_world } = self.interaction {
            if let Some(end_screen) = response.interact_pointer_pos() {
                let end_world = self.camera.screen_to_world(end_screen, viewport_center);
                self.scene.select_in_rect(egui::Rect::from_two_pos(start_world, end_world));
            }
        }
        self.interaction = InteractionState::Idle;
    }

    fn draw_selection_overlay(&self, ui: &egui::Ui, response: &egui::Response, viewport_center: egui::Pos2) {
        if let InteractionState::RubberBandSelecting { start_world } = self.interaction {
            if let Some(current_screen) = response.interact_pointer_pos() {
                let start_screen = self.camera.world_to_screen(start_world, viewport_center);
                let rect = egui::Rect::from_two_pos(start_screen, current_screen);
                ui.painter().rect_filled(rect, 0.0, egui::Color32::from_rgba_unmultiplied(80, 150, 255, 40));
                ui.painter().rect_stroke(
                    rect,
                    5.0,
                    egui::Stroke::new(1.0, egui::Color32::from_rgb(80, 150, 255)),
                    egui::StrokeKind::Middle,
                );
            }
        }
    }

    fn update_hover_cursor(&self, ui: &egui::Ui, response: &egui::Response, viewport_center: egui::Pos2) {
        if let InteractionState::ResizingItem { handle, .. } = self.interaction {
            ui.ctx().set_cursor_icon(cursor_icon_for_handle(handle));
            return;
        }
        if !matches!(self.interaction, InteractionState::Idle) {
            return;
        }
        let Some(hover_pos) = response.hover_pos() else { return };
        let world_pos = self.camera.screen_to_world(hover_pos, viewport_center);
        let threshold = EDGE_HOVER_PX / self.camera.zoom;
        if let Some((_, handle)) = self.scene.handle_at(world_pos, threshold) {
            ui.ctx().set_cursor_icon(cursor_icon_for_handle(handle));
        }
    }

    fn draw_background(&self, ui: &egui::Ui, viewport_center: egui::Pos2) {
        let screen_rect = ui.clip_rect();
        let world_min = self.camera.screen_to_world(screen_rect.min, viewport_center);
        let world_max = self.camera.screen_to_world(screen_rect.max, viewport_center);

        let start_x = (world_min.x / GRID_SPACING).floor() * GRID_SPACING;
        let start_y = (world_min.y / GRID_SPACING).floor() * GRID_SPACING;

        let cols = ((world_max.x - start_x) / GRID_SPACING).ceil().max(0.0) as usize;
        let rows = ((world_max.y - start_y) / GRID_SPACING).ceil().max(0.0) as usize;
        if cols.saturating_mul(rows) > MAX_GRID_DOTS {
            return; // too zoomed out (or degenerate zoom) — skip the grid rather than hang
        }

        let dot_color = egui::Color32::from_gray(90);

        let mut y = start_y;
        while y <= world_max.y {
            let mut x = start_x;
            while x <= world_max.x {
                let screen_pos = self.camera.world_to_screen(egui::pos2(x, y), viewport_center);
                ui.painter().circle_filled(screen_pos, GRID_DOT_RADIUS, dot_color);
                x += GRID_SPACING;
            }
            y += GRID_SPACING;
        }
    }
}

impl eframe::App for MainApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ui, |ui| {
            let response = ui.allocate_response(ui.available_size(), egui::Sense::click_and_drag());
            let viewport_center = response.rect.center();

            let space_held = ui.ctx().input(|i| i.key_down(egui::Key::Space));
            let scroll_delta = ui.ctx().input(|i| i.smooth_scroll_delta.y);

            if scroll_delta != 0.0 {
                if let Some(hover) = response.hover_pos() {
                    let factor = (scroll_delta * ZOOM_SPEED).exp();
                    self.camera.zoom_at(hover, viewport_center, factor);
                }
            }

            if response.clicked() {
                self.handle_click(&response, viewport_center);
            }
            if response.drag_started() {
                self.begin_interaction(&response, space_held, viewport_center);
            }
            if response.dragged() {
                self.apply_interaction(&response, viewport_center);
            }
            if response.drag_stopped() {
                self.finish_interaction(&response, viewport_center);
            }

            self.update_hover_cursor(ui, &response, viewport_center);

            self.draw_background(ui, viewport_center);
            self.scene.draw(ui, &self.camera, viewport_center);
            self.draw_selection_overlay(ui, &response, viewport_center);
        });

        ui.ctx().request_repaint();
    }
}
