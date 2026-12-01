//! Ground, gravity and the game-mode player. Millimetres, Z-up.
//!
//! The model falls straight down onto the ground (no tipping). The player is a capsule moved by
//! rapier's kinematic character controller against the ground and the model's exact triangles.
//! Everything scales with the player's height, so a 50 mm figure walks around a 3D print the way
//! a person walks around a statue.

use glam::Vec3;
use rapier3d::control::{CharacterAutostep, CharacterLength, KinematicCharacterController};
use rapier3d::prelude::*;

/// Real-world reference: a 1.8 m person, 9.81 m/s².
const HUMAN_HEIGHT_MM: f32 = 1800.0;
const GRAVITY_MM: f32 = 9810.0;
const MAX_DT: f32 = 1.0 / 30.0;

#[derive(Clone, Copy, Debug, Default)]
pub struct PlayerInput {
    /// -1..1, forward along the look direction.
    pub forward: f32,
    /// -1..1, to the right.
    pub right: f32,
    pub run: bool,
    pub jump: bool,
    /// Walking speed of a full-size person in m/s; the walker moves proportionally to its height.
    /// None uses the built-in walk and run speeds.
    pub speed_mps: Option<f32>,
}

pub struct Player {
    /// Feet position.
    pub position: Vec3,
    /// Radians around +Z; 0 looks along +X.
    pub yaw: f32,
    /// Radians above the horizon.
    pub pitch: f32,
    pub height: f32,
    vz: f32,
    pub grounded: bool,
}

impl Player {
    pub fn eye(&self) -> Vec3 {
        self.position + Vec3::Z * self.height * 0.92
    }

    pub fn look_dir(&self) -> Vec3 {
        let (sy, cy) = self.yaw.sin_cos();
        let (sp, cp) = self.pitch.sin_cos();
        Vec3::new(cp * cy, cp * sy, sp)
    }

    fn scale(&self) -> f32 {
        self.height / HUMAN_HEIGHT_MM
    }

    fn radius(&self) -> f32 {
        self.height * 0.2
    }
}

struct Model {
    lowest_z: f32,
    offset_z: f32,
    vz: f32,
    body: Option<RigidBodyHandle>,
}

pub struct World {
    bodies: RigidBodySet,
    colliders: ColliderSet,
    broad_phase: BroadPhaseBvh,
    narrow_phase: NarrowPhase,
    islands: IslandManager,
    pipeline: PhysicsPipeline,
    params: IntegrationParameters,
    impulse_joints: ImpulseJointSet,
    multibody_joints: MultibodyJointSet,
    soft_bodies: SoftBodySet,
    ccd: CCDSolver,
    model: Option<Model>,
    pub player: Option<Player>,
    /// Player height in mm; sets gravity, speeds and jump height.
    pub player_height: f32,
}

impl Default for World {
    fn default() -> Self {
        let mut colliders = ColliderSet::new();
        colliders.insert(ColliderBuilder::halfspace(
            rapier3d::na::Unit::new_unchecked(Vector::Z),
        ));
        Self {
            bodies: RigidBodySet::new(),
            colliders,
            broad_phase: BroadPhaseBvh::new(),
            narrow_phase: NarrowPhase::new(),
            islands: IslandManager::new(),
            pipeline: PhysicsPipeline::new(),
            params: IntegrationParameters::default(),
            impulse_joints: ImpulseJointSet::new(),
            multibody_joints: MultibodyJointSet::new(),
            soft_bodies: SoftBodySet::new(),
            ccd: CCDSolver::new(),
            model: None,
            player: None,
            player_height: HUMAN_HEIGHT_MM,
        }
    }
}

impl World {
    /// Player height that makes the model read as a statue: a third of its largest extent, 15 mm..1.8 m.
    pub fn auto_player_height(lo: Vec3, hi: Vec3) -> f32 {
        ((hi - lo).max_element() / 3.0).clamp(15.0, HUMAN_HEIGHT_MM)
    }

    fn gravity(&self) -> f32 {
        GRAVITY_MM * self.player_height / HUMAN_HEIGHT_MM
    }

    /// Replaces the model. A model below the ground is lifted onto it at once; one above it falls.
    pub fn set_model(&mut self, lo: Vec3, hi: Vec3) {
        self.clear_model();
        self.player_height = Self::auto_player_height(lo, hi);
        self.params.length_unit = self.player_height;
        self.model = Some(Model {
            lowest_z: lo.z,
            offset_z: (-lo.z).max(0.0),
            vz: 0.0,
            body: None,
        });
        self.player = None;
    }

    /// Removes the model and its collision body.
    pub fn clear_model(&mut self) {
        if let Some(handle) = self.model.take().and_then(|m| m.body) {
            self.bodies.remove(
                handle,
                &mut self.islands,
                &mut self.colliders,
                &mut self.impulse_joints,
                &mut self.multibody_joints,
                &mut self.soft_bodies,
                true,
            );
        }
    }

    /// How far the model has moved from where the file placed it.
    pub fn model_offset(&self) -> Vec3 {
        Vec3::Z * self.model.as_ref().map_or(0.0, |m| m.offset_z)
    }

    /// Gives the player the model's triangles to collide with (file coordinates, mm).
    /// Call once when game mode starts; building the collision tree takes time for big meshes.
    pub fn set_model_collision(
        &mut self,
        vertices: &[Vec3],
        triangles: Vec<[u32; 3]>,
    ) -> Result<(), String> {
        let Some(model) = &mut self.model else {
            return Ok(());
        };
        if model.body.is_some() || triangles.is_empty() {
            return Ok(());
        }
        let vertices = vertices
            .iter()
            .map(|v| Vector::new(v.x, v.y, v.z))
            .collect();
        let collider = ColliderBuilder::trimesh(vertices, triangles)
            .map_err(|e| format!("model collision: {e}"))?;
        let body = self.bodies.insert(
            RigidBodyBuilder::kinematic_position_based().translation(Vector::new(
                0.0,
                0.0,
                model.offset_z,
            )),
        );
        self.colliders
            .insert_with_parent(collider, body, &mut self.bodies);
        model.body = Some(body);
        Ok(())
    }

    pub fn has_model_collision(&self) -> bool {
        self.model.as_ref().is_some_and(|m| m.body.is_some())
    }

    /// Places the player on the ground in front of the model, looking at it.
    pub fn spawn_player(&mut self, look_at: Vec3, from_yaw: f32, distance: f32) {
        let (s, c) = from_yaw.sin_cos();
        let position = Vec3::new(look_at.x + c * distance, look_at.y + s * distance, 0.0);
        let to = look_at - position;
        self.player = Some(Player {
            position,
            yaw: to.y.atan2(to.x),
            pitch: 0.0,
            height: self.player_height,
            vz: 0.0,
            grounded: false,
        });
    }

    pub fn step(&mut self, dt: f32, input: PlayerInput) {
        let dt = dt.clamp(0.0, MAX_DT);
        let g = self.gravity();
        if let Some(m) = &mut self.model {
            let rest = -m.lowest_z;
            if m.offset_z > rest {
                m.vz -= g * dt;
                m.offset_z = (m.offset_z + m.vz * dt).max(rest);
            }
            if m.offset_z <= rest {
                m.vz = 0.0;
            }
            if let Some(body) = m.body.and_then(|b| self.bodies.get_mut(b)) {
                body.set_next_kinematic_translation(Vector::new(0.0, 0.0, m.offset_z));
            }
        }
        // Updates collider positions and the broad phase the character controller queries.
        self.params.dt = dt.max(1e-4);
        self.pipeline.step(
            Vector::ZERO,
            &self.params,
            &mut self.islands,
            &mut self.broad_phase,
            &mut self.narrow_phase,
            &mut self.bodies,
            &mut self.colliders,
            &mut self.impulse_joints,
            &mut self.multibody_joints,
            &mut self.soft_bodies,
            &mut self.ccd,
            &(),
            &(),
        );
        self.move_player(dt, input, g);
    }

    fn move_player(&mut self, dt: f32, input: PlayerInput, g: f32) {
        let Some(p) = &mut self.player else { return };
        let s = p.scale();
        let (sy, cy) = p.yaw.sin_cos();
        let forward = Vec3::new(cy, sy, 0.0);
        let right = Vec3::new(sy, -cy, 0.0);
        let wish = (forward * input.forward + right * input.right).clamp_length_max(1.0);
        let speed = input
            .speed_mps
            .map_or(if input.run { 3000.0 } else { 1400.0 }, |v| v * 1000.0)
            * s;
        if p.grounded && input.jump {
            p.vz = (2.0 * g * 0.45 * p.height).sqrt();
        }
        p.vz -= g * dt;
        let desired = wish * speed * dt + Vec3::Z * p.vz * dt;

        let r = p.radius();
        let shape = Capsule::new_z(p.height * 0.5 - r, r);
        let center = p.position + Vec3::Z * p.height * 0.5;
        let controller = KinematicCharacterController {
            up: Vector::Z,
            offset: CharacterLength::Relative(0.02),
            autostep: Some(CharacterAutostep {
                max_height: CharacterLength::Relative(0.3),
                min_width: CharacterLength::Relative(0.2),
                include_dynamic_bodies: false,
            }),
            snap_to_ground: Some(CharacterLength::Relative(0.1)),
            ..Default::default()
        };
        let queries = self.broad_phase.as_query_pipeline(
            self.narrow_phase.query_dispatcher(),
            &self.bodies,
            &self.colliders,
            QueryFilter::default(),
        );
        let moved = controller.move_shape(
            dt.max(1e-4),
            &queries,
            &shape,
            &Pose::from_translation(Vector::new(center.x, center.y, center.z)),
            Vector::new(desired.x, desired.y, desired.z),
            |_| {},
        );
        let t = moved.translation;
        p.position += Vec3::new(t.x, t.y, t.z);
        p.grounded = moved.grounded;
        if p.grounded && p.vz < 0.0 {
            p.vz = 0.0;
        }
        // Fell out of the world (should not happen with a half-space ground): put back on it.
        if p.position.z < -10.0 * p.height {
            p.position.z = 0.0;
            p.vz = 0.0;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(world: &mut World, seconds: f32, input: PlayerInput) {
        for _ in 0..(seconds * 60.0) as usize {
            world.step(1.0 / 60.0, input);
        }
    }

    #[test]
    fn clear_model_removes_collision_body() {
        let mut w = World::default();
        w.set_model(Vec3::ZERO, Vec3::splat(10.0));
        let verts = [Vec3::ZERO, Vec3::X * 10.0, Vec3::Y * 10.0];
        w.set_model_collision(&verts, vec![[0, 1, 2]]).unwrap();
        assert!(w.has_model_collision());
        w.clear_model();
        assert!(!w.has_model_collision());
        assert_eq!(w.bodies.len(), 0, "body removed from the world");
    }

    #[test]
    fn model_above_ground_falls_and_rests() {
        let mut w = World::default();
        w.set_model(Vec3::new(0., 0., 50.), Vec3::new(10., 10., 60.));
        run(&mut w, 3.0, PlayerInput::default());
        assert!(
            (w.model_offset().z + 50.0).abs() < 1e-3,
            "rests on the ground"
        );
    }

    #[test]
    fn model_below_ground_is_lifted() {
        let mut w = World::default();
        w.set_model(Vec3::new(0., 0., -20.), Vec3::new(10., 10., 0.));
        assert_eq!(w.model_offset().z, 20.0);
    }

    #[test]
    fn player_lands_and_jumps() {
        let mut w = World::default();
        w.set_model(Vec3::ZERO, Vec3::splat(300.0));
        w.spawn_player(Vec3::ZERO, 0.0, 500.0);
        w.player.as_mut().unwrap().position.z = 200.0;
        run(&mut w, 2.0, PlayerInput::default());
        let p = w.player.as_ref().unwrap();
        assert!(
            p.grounded && p.position.z.abs() < p.height * 0.1,
            "on the ground at {}",
            p.position.z
        );

        w.step(
            1.0 / 60.0,
            PlayerInput {
                jump: true,
                ..Default::default()
            },
        );
        run(&mut w, 0.15, PlayerInput::default());
        assert!(w.player.as_ref().unwrap().position.z > 5.0, "jumped");
        run(&mut w, 2.0, PlayerInput::default());
        assert!(w.player.as_ref().unwrap().grounded, "landed again");
    }

    #[test]
    fn player_is_blocked_by_model() {
        // A 300 mm cube at the origin; the player starts at x = 500 and walks towards it.
        let mut w = World::default();
        let (lo, hi) = (Vec3::new(-150., -150., 0.), Vec3::new(150., 150., 300.));
        w.set_model(lo, hi);
        let v: Vec<Vec3> = (0..8)
            .map(|i| {
                Vec3::new(
                    [lo.x, hi.x][i & 1],
                    [lo.y, hi.y][(i >> 1) & 1],
                    [lo.z, hi.z][i >> 2],
                )
            })
            .collect();
        let tris = vec![
            [0, 2, 1],
            [1, 2, 3],
            [4, 5, 6],
            [5, 7, 6],
            [0, 1, 4],
            [1, 5, 4],
            [2, 6, 3],
            [3, 6, 7],
            [0, 4, 2],
            [2, 4, 6],
            [1, 3, 5],
            [3, 7, 5],
        ];
        w.set_model_collision(&v, tris).unwrap();
        w.spawn_player(Vec3::ZERO, 0.0, 500.0);
        run(
            &mut w,
            5.0,
            PlayerInput {
                forward: 1.0,
                ..Default::default()
            },
        );
        let x = w.player.as_ref().unwrap().position.x;
        assert!(x > 150.0, "stopped outside the cube, x = {x}");
    }

    #[test]
    fn speed_scales_with_the_walker() {
        // A 180 mm walker (a tenth of a person) at 2 m/s full-size covers 200 mm in one second.
        let mut w = World::default();
        w.set_model(Vec3::ZERO, Vec3::splat(540.0));
        assert_eq!(w.player_height, 180.0);
        w.spawn_player(Vec3::new(5000.0, 0.0, 0.0), std::f32::consts::PI, 0.0);
        run(&mut w, 0.5, PlayerInput::default()); // land
        let x0 = w.player.as_ref().unwrap().position.x;
        run(
            &mut w,
            1.0,
            PlayerInput {
                forward: 1.0,
                speed_mps: Some(2.0),
                ..Default::default()
            },
        );
        let moved = (w.player.as_ref().unwrap().position.x - x0).abs();
        assert!((moved - 200.0).abs() < 10.0, "moved {moved} mm");
    }

    #[test]
    fn auto_height_is_clamped() {
        assert_eq!(
            World::auto_player_height(Vec3::ZERO, Vec3::splat(10.0)),
            15.0
        );
        assert_eq!(
            World::auto_player_height(Vec3::ZERO, Vec3::new(150., 30., 30.)),
            50.0
        );
        assert_eq!(
            World::auto_player_height(Vec3::ZERO, Vec3::splat(1e6)),
            1800.0
        );
    }
}
