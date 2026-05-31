use bevy::prelude::*;
use crate::{ROAD_LENGTH, SimSet, SimSpeed};
use crate::vehicle::Vehicle;

#[derive(Component, Clone)]
pub struct IdmParams {
    pub desired_speed: f32,       // v0, m/s
    pub time_headway: f32,        // T, s
    pub max_acceleration: f32,    // a, m/s²
    pub comfortable_decel: f32,   // b, m/s²
    pub min_gap: f32,             // s0, m
    pub delta: f32,               // acceleration exponent
}

impl Default for IdmParams {
    fn default() -> Self {
        Self {
            desired_speed: 30.0,
            time_headway: 1.5,
            max_acceleration: 1.0,
            comfortable_decel: 1.5,
            min_gap: 2.0,
            delta: 4.0,
        }
    }
}

/// Global IDM parameter template — used for spawning new vehicles and "apply to all".
#[derive(Resource, Clone)]
pub struct GlobalIdmParams {
    pub desired_speed: f32,
    pub time_headway: f32,
    pub max_acceleration: f32,
    pub comfortable_decel: f32,
    pub min_gap: f32,
}

impl Default for GlobalIdmParams {
    fn default() -> Self {
        let p = IdmParams::default();
        Self {
            desired_speed: p.desired_speed,
            time_headway: p.time_headway,
            max_acceleration: p.max_acceleration,
            comfortable_decel: p.comfortable_decel,
            min_gap: p.min_gap,
        }
    }
}

impl GlobalIdmParams {
    pub fn to_idm_params(&self) -> IdmParams {
        IdmParams {
            desired_speed: self.desired_speed,
            time_headway: self.time_headway,
            max_acceleration: self.max_acceleration,
            comfortable_decel: self.comfortable_decel,
            min_gap: self.min_gap,
            delta: 4.0,
        }
    }
}

pub struct DriverPlugin;

impl Plugin for DriverPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<GlobalIdmParams>()
            .add_systems(Update, (compute_accelerations, integrate).chain().in_set(SimSet::Physics));
    }
}

fn compute_accelerations(mut query: Query<(Entity, &mut Vehicle, &IdmParams)>) {
    let snapshot: Vec<(Entity, f32, f32, f32)> = query
        .iter()
        .map(|(e, v, _)| (e, v.position, v.velocity, v.length))
        .collect();

    for (entity, mut vehicle, params) in &mut query {
        let (gap, dv) = find_leader(entity, &vehicle, &snapshot);
        vehicle.acceleration = idm(vehicle.velocity, gap, dv, params);
    }
}

fn find_leader(ego: Entity, ego_v: &Vehicle, snapshot: &[(Entity, f32, f32, f32)]) -> (f32, f32) {
    let mut min_dist = f32::MAX;
    let mut leader_vel = ego_v.velocity;
    let mut leader_len = 0.0f32;

    for &(entity, pos, vel, len) in snapshot {
        if entity == ego {
            continue;
        }
        let dist = (pos - ego_v.position).rem_euclid(ROAD_LENGTH);
        if dist > 0.0 && dist < min_dist {
            min_dist = dist;
            leader_vel = vel;
            leader_len = len;
        }
    }

    if min_dist == f32::MAX {
        return (f32::MAX, 0.0);
    }
    let gap = (min_dist - ego_v.length / 2.0 - leader_len / 2.0).max(0.1);
    (gap, ego_v.velocity - leader_vel)
}

/// IDM: a = a_max · [1 − (v/v₀)^δ − (s*/s)²]
/// s*(v,Δv) = s₀ + max(0, v·T + v·Δv / (2√(a·b)))
fn idm(v: f32, s: f32, dv: f32, p: &IdmParams) -> f32 {
    let s_star = p.min_gap
        + (v * p.time_headway
            + v * dv / (2.0 * (p.max_acceleration * p.comfortable_decel).sqrt()))
        .max(0.0);
    p.max_acceleration * (1.0 - (v / p.desired_speed).powf(p.delta) - (s_star / s).powi(2))
}

fn integrate(mut query: Query<&mut Vehicle>, time: Res<Time>, speed: Res<SimSpeed>) {
    let dt = time.delta_secs() * speed.0;
    for mut v in &mut query {
        v.velocity = (v.velocity + v.acceleration * dt).max(0.0);
        v.position = (v.position + v.velocity * dt).rem_euclid(ROAD_LENGTH);
    }
}
