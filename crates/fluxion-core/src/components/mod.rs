// SPDX-License-Identifier: MIT OR Apache-2.0
// ============================================================
// fluxion-core — Built-in components
//
// These are the standard components every game engine needs.
// They live in fluxion-core (no rendering dependency) because:
//   - fluxion-renderer reads them to build FrameData
//   - User scripts read/write them
//   - Scene serialization handles them
//
// Each component is a plain data struct. The renderer creates
// GPU-resident resources (GpuMesh, PbrMaterial) lazily when it
// first sees a component, and caches the handles inside the component.
// The handles are NOT serialized — they are recreated on load.
// ============================================================

pub mod mesh_renderer;
pub mod camera;
pub mod camera_manager;
pub mod light;
pub mod particle_emitter;
pub mod rigid_body;
pub mod camera_controller;
pub mod animator;
pub mod animation_system;
pub mod lod;
pub mod environment;
pub mod csg;
pub mod script_behaviour;
pub mod physics_material;
pub mod audio_source;

pub use mesh_renderer::{MeshRenderer, MaterialSlot, PrimitiveType};
pub use camera::{Camera, ProjectionMode, ClearFlags};
pub use camera_manager::CameraManager;
pub use light::{Light, LightType};
pub use particle_emitter::{Particle, ParticleEmitter};
pub use rigid_body::{RigidBody, PhysicsShape, BodyType};
pub use camera_controller::{CameraController, ControllerType, CameraControllerSystem};
pub use animator::{Animator, AnimationClip, Skeleton, JointDef, JointChannel, KeyframeVec3, KeyframeQuat, MAX_JOINTS};
pub use animation_system::AnimationSystem;
pub use lod::{LodGroup, LodLevel, LodSystem};
pub use environment::{Environment, BackgroundMode, SkySettings, ToneMapMode, FogMode, AmbientSettings, FogSettings, ToneMapSettings, BloomSettings as EnvBloomSettings, SsaoSettings as EnvSsaoSettings, DofSettings, VignetteSettings, FilmSettings, sun_direction_from_angles};
pub use csg::{CsgShape, CsgOperation, CsgPrimitive, CsgSystem};
pub use script_behaviour::{ScriptBundle, ScriptEntry, ScriptField, ScriptFieldMeta, derive_script_name, scan_struct_fields};
pub use physics_material::{PhysicsMaterial, CombineMode};
pub use audio_source::{AudioSource, AudioRolloffMode, AudioSystem};
