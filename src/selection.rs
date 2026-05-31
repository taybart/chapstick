use bevy::prelude::*;
use bevy_egui::{EguiContexts, EguiPrimaryContextPass};
use crate::vehicle::Vehicle;

#[derive(Resource, Default)]
pub struct SelectedVehicle(pub Option<Entity>);

pub struct SelectionPlugin;

impl Plugin for SelectionPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<SelectedVehicle>()
            .add_systems(EguiPrimaryContextPass, handle_click);
    }
}

fn handle_click(
    mouse: Res<ButtonInput<MouseButton>>,
    windows: Query<&Window>,
    camera: Query<(&Camera, &GlobalTransform)>,
    vehicles: Query<(Entity, &Transform), With<Vehicle>>,
    mut selected: ResMut<SelectedVehicle>,
    mut contexts: EguiContexts,
) {
    // Don't steal clicks that egui is handling
    let Ok(ctx) = contexts.ctx_mut() else { return };
    if ctx.wants_pointer_input() {
        return;
    }
    if !mouse.just_pressed(MouseButton::Left) {
        return;
    }

    let Ok(window) = windows.single() else { return };
    let Some(cursor) = window.cursor_position() else { return };
    let Ok((camera, cam_transform)) = camera.single() else { return };
    let Ok(world_pos) = camera.viewport_to_world_2d(cam_transform, cursor) else { return };

    const CLICK_RADIUS: f32 = 20.0;
    let mut best: Option<(Entity, f32)> = None;

    for (entity, transform) in &vehicles {
        let d = transform.translation.truncate().distance(world_pos);
        if d < CLICK_RADIUS {
            if best.map_or(true, |(_, bd)| d < bd) {
                best = Some((entity, d));
            }
        }
    }

    // Click on empty space deselects
    selected.0 = best.map(|(e, _)| e);
}
