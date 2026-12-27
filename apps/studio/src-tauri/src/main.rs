//! WinThemr's window. The page does the showing; everything that touches the PC
//! goes through the commands here.
#![windows_subsystem = "windows"]

#[cfg(windows)]
mod commands;
#[cfg(windows)]
mod files;
#[cfg(windows)]
mod window;

#[cfg(windows)]
fn main() { window::run() }

#[cfg(not(windows))]
fn main() { eprintln!("WinThemr only works on Windows."); }
