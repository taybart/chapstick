mod driver;
mod selection;
mod spacetime;
mod ui;
mod vehicle;

use bevy::prelude::*;
use bevy_egui::EguiPlugin;
use driver::DriverPlugin;
use selection::SelectionPlugin;
use spacetime::SpaceTimePlugin;
use ui::UiPlugin;
use vehicle::VehiclePlugin;

pub const ROAD_LENGTH: f32 = 1000.0;
pub const ROAD_RADIUS: f32 = 280.0;

#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
pub enum SimSet {
    Physics,
    Render,
}

/// Global simulation time scale. 0 = paused.
#[derive(Resource)]
pub struct SimSpeed(pub f32);

impl Default for SimSpeed {
    fn default() -> Self {
        Self(1.0)
    }
}

fn main() {
    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "Traffic Simulator — IDM".into(),
                resolution: (1300, 800).into(),
                ..default()
            }),
            ..default()
        }))
        .insert_resource(ClearColor(Color::srgb(0.06, 0.06, 0.08)))
        .init_resource::<SimSpeed>()
        .configure_sets(Update, SimSet::Physics.before(SimSet::Render))
        .add_plugins(EguiPlugin::default())
        .add_plugins((VehiclePlugin, DriverPlugin, SelectionPlugin, SpaceTimePlugin, UiPlugin))
        .add_systems(Startup, setup)
        .run();
}

fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
) {
    // Shift camera right so world (0,0) appears at the centre of the non-egui area.
    // Window = 1300px, panel = 420px → road area = 880px, centred at screen x=440.
    // Window centre = 650px. Offset = 650-440 = 210 world units to the right.
    commands.spawn((
        Camera2d,
        Transform::from_xyz(210.0, 0.0, 0.0),
    ));

    // Road ring
    commands.spawn((
        Mesh2d(meshes.add(Annulus::new(ROAD_RADIUS - 22.0, ROAD_RADIUS + 22.0))),
        MeshMaterial2d(materials.add(Color::srgb(0.20, 0.20, 0.20))),
        Transform::default(),
    ));
}
