//! Extra notification channels for Laravel for Rust.
//!
//! Each channel lives behind a Cargo feature of the same name. Channels register themselves, so
//! there is no service provider to add: mark a notification method with `#[via(Discord)]` and
//! implement `Receives<Discord>` on the notifiable.

#[cfg(feature = "discord")]
pub mod discord;

#[cfg(feature = "discord")]
pub use discord::{Discord, DiscordMessage, Embed, EmbedField, EmbedFooter, EmbedImage};
