// Copyright (c) 2022-2023 Yuki Kishimoto
// Copyright (c) 2023-2025 Rust Nostr Developers
// Distributed under the MIT software license

use nostr_sdk::relay;
use uniffi::Enum;

#[derive(Enum)]
pub enum RelayStatus {
    /// Initialized
    Initialized,
    /// Connecting
    Connecting,
    /// Connected
    Connected,
    /// Disconnected, will retry to connect again
    Disconnected,
    /// No connection or automatic retry is scheduled. Call connect to reconnect.
    Idle,
    /// The relay has been banned.
    Banned,
    /// Relay is sleeping
    Sleeping,
    /// Shutdown
    Shutdown,
    /// Unknown
    Unknown,
}

impl From<relay::RelayStatus> for RelayStatus {
    fn from(value: relay::RelayStatus) -> Self {
        match value {
            relay::RelayStatus::Initialized => Self::Initialized,
            relay::RelayStatus::Connecting => Self::Connecting,
            relay::RelayStatus::Connected => Self::Connected,
            relay::RelayStatus::Disconnected => Self::Disconnected,
            relay::RelayStatus::Idle => Self::Idle,
            relay::RelayStatus::Banned => Self::Banned,
            relay::RelayStatus::Sleeping => Self::Sleeping,
            relay::RelayStatus::Shutdown => Self::Shutdown,
            _ => Self::Unknown,
        }
    }
}
