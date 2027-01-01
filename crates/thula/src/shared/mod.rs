//! What Windows and macOS have in common. Linux has its own microphone, icon and keys, and only
//! GNOME shows this wave: Omarchy has its own too.

#[cfg(not(target_os = "linux"))]
pub mod keys;
#[cfg(not(target_os = "linux"))]
pub mod recorder;
#[cfg(not(target_os = "linux"))]
pub mod sound;
#[cfg(not(target_os = "linux"))]
pub mod tray;
pub mod wave;
