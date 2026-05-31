use bevy::asset::RenderAssetUsages;
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat, TextureUsages};
use bevy_egui::{egui, EguiTextureHandle, EguiUserTextures};
use crate::{ROAD_LENGTH, SimSet, SimSpeed};
use crate::vehicle::Vehicle;

pub const ST_WIDTH: usize = 600;
pub const ST_HEIGHT: usize = 300;

#[derive(Resource)]
pub struct SpaceTimeDiagram {
    pub handle: Handle<Image>,
    pub texture_id: egui::TextureId,
}

pub struct SpaceTimePlugin;

impl Plugin for SpaceTimePlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, setup_spacetime)
            .add_systems(Update, update_spacetime.in_set(SimSet::Render));
    }
}

fn setup_spacetime(
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
    mut egui_textures: ResMut<EguiUserTextures>,
) {
    let size = Extent3d {
        width: ST_WIDTH as u32,
        height: ST_HEIGHT as u32,
        depth_or_array_layers: 1,
    };
    // Fill with dark background
    let data: Vec<u8> = [20u8, 20, 20, 255].iter().cycle().take(ST_WIDTH * ST_HEIGHT * 4).cloned().collect();
    let mut image = Image::new(
        size,
        TextureDimension::D2,
        data,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::MAIN_WORLD | RenderAssetUsages::RENDER_WORLD,
    );
    image.texture_descriptor.usage = TextureUsages::TEXTURE_BINDING | TextureUsages::COPY_DST;

    let handle = images.add(image);
    let texture_id = egui_textures.add_image(EguiTextureHandle::Weak(handle.id()));
    commands.insert_resource(SpaceTimeDiagram { handle, texture_id });
}

fn update_spacetime(
    vehicles: Query<&Vehicle>,
    mut images: ResMut<Assets<Image>>,
    st: Res<SpaceTimeDiagram>,
    speed: Res<SimSpeed>,
) {
    if speed.0 == 0.0 {
        return;
    }

    let Some(image) = images.get_mut(&st.handle) else { return };
    let Some(data) = image.data.as_mut() else { return };

    let row_stride = ST_WIDTH * 4;

    // Scroll existing rows up by one (oldest row drops off top)
    data.copy_within(row_stride.., 0);

    // Fill the new bottom row with background colour
    let last = (ST_HEIGHT - 1) * row_stride;
    for chunk in data[last..].chunks_exact_mut(4) {
        chunk.copy_from_slice(&[20, 20, 20, 255]);
    }

    // Paint each vehicle as a coloured pixel in the new row
    for v in &vehicles {
        let col = ((v.position / ROAD_LENGTH) * (ST_WIDTH - 1) as f32) as usize;
        let t = (v.velocity / 30.0).clamp(0.0, 1.0);
        let r = ((1.0 - t * 0.85) * 255.0) as u8;
        let g = (t * 0.9 * 255.0) as u8;
        let idx = last + col * 4;
        if idx + 3 < data.len() {
            data[idx..idx + 4].copy_from_slice(&[r, g, 13, 255]);
        }
    }
}
