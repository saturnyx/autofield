//! # autofield
//!
//! A top-down 2D robot-driving playground: WASD/gamepad driving with drift,
//! a JSON-defined field with hard (colliding) and soft (decorative) props,
//! rapier2d physics, and an in-game draggable tuning panel.
//!
//! The `autofield` binary is a thin wrapper around this library; everything
//! it does is available as API:
//!
//! - [`Field`] loads a field layout from JSON and spawns colliders.
//! - [`Physics`] is the rapier2d world (zero gravity, top-down).
//! - [`Robot`] is the player body; [`Robot::drive`] applies input per frame.
//! - [`Tuning`] holds the live-adjustable constants and draws its own panel.
//! - [`PanCamera`] is the pan/zoom view.
//!
//! A typical frame is: read input, `robot.drive(&mut physics, &tuning)`,
//! `physics.step(dt)`, `robot.sync(&physics)`, then render.

pub mod camera;
pub mod field;
pub mod physics;
pub mod robot;
pub mod tuning;

pub use camera::PanCamera;
pub use field::{Field, Prop};
pub use physics::Physics;
pub use robot::Robot;
pub use tuning::Tuning;

/// The field layout bundled with the crate (`assets/fields/test.json`),
/// ready for [`Field::from_str`].
pub const SAMPLE_FIELD_JSON: &str = include_str!("../assets/fields/test.json");
