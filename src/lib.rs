mod app;
pub mod config;
mod console;
pub mod events;
pub mod listeners;
pub mod models;
mod modules;
pub mod routes;
#[path = "../database/seeders/mod.rs"]
pub mod seeders;
pub mod testing;

pub use app::{configure, create};

// View `.sao` dùng `@use saolaui::…`: saola:build tìm crate qua cargo metadata, mã Rust không gọi trực tiếp.
use saola_ui as _;
