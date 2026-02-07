//! VORTEX Desktop Application Entry Point
//!
//! This is the main entry point for the Tauri desktop application.
//! All application logic is in lib.rs to support both desktop and mobile.

#![cfg_attr(
    all(not(debug_assertions), target_os = "windows"),
    windows_subsystem = "windows"
)]

fn main() {
    vertex::run()
}
