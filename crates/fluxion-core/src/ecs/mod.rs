// SPDX-License-Identifier: MIT OR Apache-2.0
// ============================================================
// fluxion-core — ECS module
// ============================================================

pub mod entity;
pub mod component;
pub mod world;

pub use entity::EntityId;
pub use component::Component;
pub use world::ECSWorld;
