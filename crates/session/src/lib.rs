//! The app's state and what the window shows of it, with every text already in words. Both
//! windows (Tauri and GPUI) sit on top of this crate; nothing here knows how they draw.

pub mod chat;
pub mod chests;
pub mod demo;
pub mod events;
pub mod participants;
pub mod problems;
pub mod round;
pub mod sign_in;
pub mod state;
pub mod update;
