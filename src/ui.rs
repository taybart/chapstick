use bevy::prelude::*;
use bevy_egui::{egui, EguiContexts, EguiPrimaryContextPass};
use crate::SimSpeed;
use crate::driver::{GlobalIdmParams, IdmParams};
use crate::vehicle::{Vehicle, VehicleAssets, spawn_one_vehicle};
use crate::selection::SelectedVehicle;
use crate::spacetime::{SpaceTimeDiagram, ST_WIDTH, ST_HEIGHT};
use crate::ROAD_LENGTH;

pub struct UiPlugin;

impl Plugin for UiPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(EguiPrimaryContextPass, draw_ui);
    }
}

fn draw_ui(
    mut contexts: EguiContexts,
    mut sim_speed: ResMut<SimSpeed>,
    mut global: ResMut<GlobalIdmParams>,
    st: Res<SpaceTimeDiagram>,
    mut vehicle_query: Query<(Entity, &Vehicle, &mut IdmParams)>,
    mut selected: ResMut<SelectedVehicle>,
    mut commands: Commands,
    assets: Res<VehicleAssets>,
    mut materials: ResMut<Assets<ColorMaterial>>,
) {
    let Ok(ctx) = contexts.ctx_mut() else { return };

    egui::SidePanel::right("controls")
        .exact_width(420.0)
        .show(ctx, |ui| {
            egui::ScrollArea::vertical().show(ui, |ui| {
                // ── Simulation controls ──────────────────────────────────
                ui.heading("Simulation");
                ui.horizontal(|ui| {
                    let cur = sim_speed.0;
                    for (label, val) in [("⏸", 0.0f32), ("½×", 0.5), ("1×", 1.0), ("2×", 2.0), ("4×", 4.0)] {
                        let selected_btn = (cur - val).abs() < 0.01;
                        if ui.selectable_label(selected_btn, label).clicked() {
                            sim_speed.0 = val;
                        }
                    }
                });

                // ── Global IDM parameters ─────────────────────────────────
                ui.separator();
                ui.heading("IDM Parameters");
                ui.label(egui::RichText::new("Affects all vehicles").small().weak());

                let mut changed = false;
                changed |= ui.add(egui::Slider::new(&mut global.desired_speed, 10.0..=50.0)
                    .text("Desired speed (m/s)").step_by(0.5)).changed();
                changed |= ui.add(egui::Slider::new(&mut global.time_headway, 0.5..=4.0)
                    .text("Time headway (s)").step_by(0.1)).changed();
                changed |= ui.add(egui::Slider::new(&mut global.max_acceleration, 0.1..=4.0)
                    .text("Max accel (m/s²)").step_by(0.1)).changed();
                changed |= ui.add(egui::Slider::new(&mut global.comfortable_decel, 0.5..=6.0)
                    .text("Comfort decel (m/s²)").step_by(0.1)).changed();
                changed |= ui.add(egui::Slider::new(&mut global.min_gap, 0.5..=15.0)
                    .text("Min gap (m)").step_by(0.5)).changed();

                if changed {
                    let params = global.to_idm_params();
                    for (_, _, mut p) in &mut vehicle_query {
                        *p = params.clone();
                    }
                }

                // ── Vehicles ─────────────────────────────────────────────
                ui.separator();
                ui.heading("Vehicles");
                let count = vehicle_query.iter().count();
                ui.label(format!("Count: {count}"));

                ui.horizontal(|ui| {
                    if ui.button("＋ Add").clicked() {
                        // Find the largest gap and insert there
                        let mut positions: Vec<f32> = vehicle_query.iter().map(|(_, v, _)| v.position).collect();
                        positions.sort_by(|a, b| a.partial_cmp(b).unwrap());
                        let insert_pos = best_insert_position(&positions);
                        let params = global.to_idm_params();
                        spawn_one_vehicle(&mut commands, &mut materials, assets.mesh.clone(), insert_pos, params);
                    }
                    let remove_label = if selected.0.is_some() { "－ Remove Selected" } else { "－ Remove Slowest" };
                    if ui.button(remove_label).clicked() {
                        if let Some(entity) = selected.0 {
                            commands.entity(entity).despawn();
                            selected.0 = None;
                        } else {
                            // Remove the slowest vehicle (bottleneck)
                            if let Some((entity, _, _)) = vehicle_query.iter().min_by(|(_, a, _), (_, b, _)| {
                                a.velocity.partial_cmp(&b.velocity).unwrap()
                            }) {
                                commands.entity(entity).despawn();
                            }
                        }
                    }
                });

                // ── Selected vehicle ──────────────────────────────────────
                ui.separator();
                if let Some(sel_entity) = selected.0 {
                    if let Ok((_, vehicle, mut params)) = vehicle_query.get_mut(sel_entity) {
                        ui.heading("Selected Vehicle");
                        ui.label(format!(
                            "Speed: {:.1} m/s ({:.0} km/h)   Accel: {:+.2} m/s²",
                            vehicle.velocity,
                            vehicle.velocity * 3.6,
                            vehicle.acceleration
                        ));
                        ui.label(format!("Position: {:.0} m", vehicle.position));

                        ui.add_space(4.0);
                        ui.label(egui::RichText::new("Override this vehicle's params:").small());
                        ui.add(egui::Slider::new(&mut params.desired_speed, 10.0..=50.0).text("Desired speed").step_by(0.5));
                        ui.add(egui::Slider::new(&mut params.time_headway, 0.5..=4.0).text("Time headway").step_by(0.1));
                        ui.add(egui::Slider::new(&mut params.max_acceleration, 0.1..=4.0).text("Max accel").step_by(0.1));
                        ui.add(egui::Slider::new(&mut params.comfortable_decel, 0.5..=6.0).text("Comfort decel").step_by(0.1));
                        ui.add(egui::Slider::new(&mut params.min_gap, 0.5..=15.0).text("Min gap").step_by(0.5));

                        if ui.button("Reset to Global").clicked() {
                            *params = global.to_idm_params();
                        }
                    } else {
                        // Entity was despawned, clear selection
                        selected.0 = None;
                        ui.label("No vehicle selected");
                    }
                } else {
                    ui.label(egui::RichText::new("Click a vehicle to inspect / edit").weak());
                }

                // ── Space-time diagram ────────────────────────────────────
                ui.separator();
                ui.heading("Space-Time Diagram");
                ui.label(egui::RichText::new("↑ time    → position on road").small().weak());

                let available = ui.available_width();
                let h = available * ST_HEIGHT as f32 / ST_WIDTH as f32;
                ui.image(egui::load::SizedTexture::new(st.texture_id, [available, h]));

                // ── Stats ─────────────────────────────────────────────────
                ui.separator();
                let velocities: Vec<f32> = vehicle_query.iter().map(|(_, v, _)| v.velocity).collect();
                if !velocities.is_empty() {
                    let avg = velocities.iter().sum::<f32>() / velocities.len() as f32;
                    let stopped = velocities.iter().filter(|&&s| s < 1.0).count();
                    let max_v = velocities.iter().cloned().fold(0.0f32, f32::max);
                    ui.label(format!("Avg: {avg:.1} m/s  ({:.0} km/h)", avg * 3.6));
                    ui.label(format!("Max: {max_v:.1} m/s  Stopped: {stopped}"));
                }
            });
        });
}

/// Find the road position that maximises the minimum gap to existing vehicles.
fn best_insert_position(sorted_positions: &[f32]) -> f32 {
    if sorted_positions.is_empty() {
        return 0.0;
    }
    let n = sorted_positions.len();
    let mut best_gap = 0.0f32;
    let mut best_pos = 0.0f32;

    for i in 0..n {
        let a = sorted_positions[i];
        let b = sorted_positions[(i + 1) % n];
        let gap = (b - a).rem_euclid(ROAD_LENGTH);
        if gap > best_gap {
            best_gap = gap;
            best_pos = (a + gap / 2.0).rem_euclid(ROAD_LENGTH);
        }
    }
    best_pos
}
