#![deny(unsafe_op_in_unsafe_fn)]

pub mod account;
pub mod assets;
pub mod autostart;
pub mod capture;
pub mod clipboard;
pub mod commands;
pub mod diagnostics;
pub mod editor;
pub mod error;
pub mod region_choice;
pub mod region_frame;
pub mod review;
pub mod settings;
pub mod shell;
pub mod video;

pub use error::{AppError, AppResult};

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    shell::run();
}
