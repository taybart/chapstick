use bevy::prelude::*;
use crate::{ROAD_LENGTH, ROAD_RADIUS, SimSet};
use crate::driver::IdmParams;
use crate::selection::SelectedVehicle;

#[derive(Component)]
pub struct Vehicle {
    pub position: f32,
    pub velocity: f32,
    pub acceleration: f32,
    pub length: f32,
}

/// Shared mesh handle for all vehicles so we can spawn new ones cheaply.
#[derive(Resource)]
pub struct VehicleAssets {
    pub mesh: Handle<Mesh>,
}

pub struct VehiclePlugin;

impl Plugin for VehiclePlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, spawn_vehicles)
            .add_systems(Update, (sync_transforms, sync_colors).in_set(SimSet::Render));
    }
}

pub fn spawn_vehicles(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
) {
    let count = 30;
    let spacing = ROAD_LENGTH / count as f32;
    let mesh = meshes.add(Rectangle::new(16.0, 8.0));

    commands.insert_resource(VehicleAssets { mesh: mesh.clone() });

    for i in 0..count {
        let velocity = if i == 0 { 8.0 } else { 28.0 };
        let params = IdmParams {
            desired_speed: 25.0 + (i % 5) as f32 * 2.5,
            time_headway: 1.0 + (i % 3) as f32 * 0.5,
            ..IdmParams::default()
        };
        commands.spawn((
            Vehicle {
                position: i as f32 * spacing,
                velocity,
                acceleration: 0.0,
                length: 5.0,
            },
            params,
            Mesh2d(mesh.clone()),
            MeshMaterial2d(materials.add(ColorMaterial::default())),
            Transform::default(),
        ));
    }
}

pub fn spawn_one_vehicle(
    commands: &mut Commands,
    materials: &mut Assets<ColorMaterial>,
    mesh: Handle<Mesh>,
    position: f32,
    params: IdmParams,
) {
    commands.spawn((
        Vehicle { position, velocity: params.desired_speed * 0.9, acceleration: 0.0, length: 5.0 },
        params,
        Mesh2d(mesh),
        MeshMaterial2d(materials.add(ColorMaterial::default())),
        Transform::default(),
    ));
}

fn sync_transforms(mut query: Query<(&Vehicle, &mut Transform)>) {
    for (v, mut t) in &mut query {
        let angle = (v.position / ROAD_LENGTH) * std::f32::consts::TAU;
        t.translation = Vec3::new(
            ROAD_RADIUS * angle.cos(),
            ROAD_RADIUS * angle.sin(),
            1.0,
        );
        t.rotation = Quat::from_rotation_z(angle + std::f32::consts::FRAC_PI_2);
    }
}

fn sync_colors(
    query: Query<(Entity, &Vehicle, &MeshMaterial2d<ColorMaterial>)>,
    mut materials: ResMut<Assets<ColorMaterial>>,
    selected: Res<SelectedVehicle>,
) {
    for (entity, v, mat) in &query {
        let Some(m) = materials.get_mut(&mat.0) else { continue };
        if selected.0 == Some(entity) {
            m.color = Color::WHITE;
        } else {
            let t = (v.velocity / 30.0).clamp(0.0, 1.0);
            m.color = Color::srgb(1.0 - t * 0.85, t * 0.9, 0.05);
        }
    }
}
