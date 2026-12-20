//! Values about the chat connection that the UI shows (and translates).

/// Where the chat connection stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChatStatus {
    /// First attempt in progress.
    Connecting,
    /// Joined the channel; messages are flowing.
    Live,
    /// The connection dropped and a new attempt is coming.
    Reconnecting,
    /// Connected, but Twitch never confirmed the channel: the name is probably wrong.
    ChannelNotFound,
    /// Disconnected on purpose.
    Off,
}
