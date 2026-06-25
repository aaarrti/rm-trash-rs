#![cfg_attr(
    not(any(target_os = "linux", target_os = "macos", target_os = "windows")),
    allow(dead_code, unused_imports)
)]

#[cfg(not(any(target_os = "linux", target_os = "macos", target_os = "windows")))]
compile_error!("trash only supports Linux, macOS, and Windows");

pub mod app;
pub mod cli;
pub mod fs;
pub mod planning;
pub mod trash_adapter;
