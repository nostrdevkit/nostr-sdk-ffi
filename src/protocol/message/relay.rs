// Copyright (c) 2022-2023 Yuki Kishimoto
// Copyright (c) 2023-2025 Rust Nostr Developers
// Distributed under the MIT software license

use core::ops::Deref;
use std::borrow::Cow;
use std::sync::Arc;

use nostr::message::{self, SubscriptionId};
use uniffi::{Enum, Object};

use crate::error::Result;
use crate::protocol::event::{Event, EventId};

/// Machine-readable prefixes for `OK` and `CLOSED` relay messages
#[derive(Enum)]
pub enum MachineReadablePrefix {
    /// Duplicate
    ///
    /// <https://github.com/nostr-protocol/nips/blob/master/01.md>
    Duplicate,
    /// POW
    ///
    /// <https://github.com/nostr-protocol/nips/blob/master/01.md>
    Pow,
    /// Blocked
    ///
    /// <https://github.com/nostr-protocol/nips/blob/master/01.md>
    Blocked,
    /// Rate limited
    ///
    /// <https://github.com/nostr-protocol/nips/blob/master/01.md>
    RateLimited,
    /// Invalid
    ///
    /// <https://github.com/nostr-protocol/nips/blob/master/01.md>
    Invalid,
    /// Error
    ///
    /// <https://github.com/nostr-protocol/nips/blob/master/01.md>
    Error,
    /// Unsupported
    ///
    /// <https://github.com/nostr-protocol/nips/blob/master/01.md>
    Unsupported,
    /// Authentication required
    ///
    /// <https://github.com/nostr-protocol/nips/blob/master/42.md>
    AuthRequired,
    /// Restricted
    ///
    /// <https://github.com/nostr-protocol/nips/blob/master/42.md>
    Restricted,
}

impl From<MachineReadablePrefix> for message::MachineReadablePrefix {
    fn from(prefix: MachineReadablePrefix) -> Self {
        match prefix {
            MachineReadablePrefix::Duplicate => Self::Duplicate,
            MachineReadablePrefix::Pow => Self::Pow,
            MachineReadablePrefix::Blocked => Self::Blocked,
            MachineReadablePrefix::RateLimited => Self::RateLimited,
            MachineReadablePrefix::Invalid => Self::Invalid,
            MachineReadablePrefix::Error => Self::Error,
            MachineReadablePrefix::Unsupported => Self::Unsupported,
            MachineReadablePrefix::AuthRequired => Self::AuthRequired,
            MachineReadablePrefix::Restricted => Self::Restricted,
        }
    }
}

#[derive(Enum)]
pub enum RelayMessageEnum {
    EventMsg {
        subscription_id: String,
        event: Arc<Event>,
    },
    Ok {
        event_id: Arc<EventId>,
        status: bool,
        message: String,
    },
    EndOfStoredEvents {
        subscription_id: String,
    },
    Notice {
        message: String,
    },
    Closed {
        subscription_id: String,
        message: String,
    },
    Auth {
        challenge: String,
    },
    Count {
        subscription_id: String,
        count: u64,
    },
    NegMsg {
        subscription_id: String,
        message: String,
    },
    NegErr {
        subscription_id: String,
        message: String,
    },
}

impl<'a> From<message::RelayMessage<'a>> for RelayMessageEnum {
    fn from(value: message::RelayMessage<'a>) -> Self {
        match value {
            message::RelayMessage::Event {
                subscription_id,
                event,
            } => Self::EventMsg {
                subscription_id: subscription_id.to_string(),
                event: Arc::new(event.as_ref().clone().into()),
            },
            message::RelayMessage::Closed {
                subscription_id,
                message,
            } => Self::Closed {
                subscription_id: subscription_id.to_string(),
                message: message.into_owned(),
            },
            message::RelayMessage::Notice(message) => Self::Notice {
                message: message.into_owned(),
            },
            message::RelayMessage::EndOfStoredEvents {
                subscription_id, ..
            } => Self::EndOfStoredEvents {
                subscription_id: subscription_id.to_string(),
            },
            message::RelayMessage::Ok {
                event_id,
                status,
                message,
            } => Self::Ok {
                event_id: Arc::new(event_id.into()),
                status,
                message: message.into_owned(),
            },
            message::RelayMessage::Auth { challenge } => Self::Auth {
                challenge: challenge.into_owned(),
            },
            message::RelayMessage::Count {
                subscription_id,
                count,
            } => Self::Count {
                subscription_id: subscription_id.to_string(),
                count: count as u64,
            },
            message::RelayMessage::NegMsg {
                subscription_id,
                message,
            } => Self::NegMsg {
                subscription_id: subscription_id.to_string(),
                message: message.into_owned(),
            },
            message::RelayMessage::NegErr {
                subscription_id,
                message,
            } => Self::NegErr {
                subscription_id: subscription_id.to_string(),
                message: message.into_owned(),
            },
        }
    }
}

impl From<RelayMessageEnum> for message::RelayMessage<'static> {
    fn from(value: RelayMessageEnum) -> Self {
        match value {
            RelayMessageEnum::EventMsg {
                subscription_id,
                event,
            } => Self::event(
                SubscriptionId::new(subscription_id),
                event.as_ref().deref().clone(),
            ),
            RelayMessageEnum::Closed {
                subscription_id,
                message,
            } => Self::closed(SubscriptionId::new(subscription_id), message),
            RelayMessageEnum::Notice { message } => Self::notice(message),
            RelayMessageEnum::EndOfStoredEvents { subscription_id } => {
                Self::eose(SubscriptionId::new(subscription_id))
            }
            RelayMessageEnum::Ok {
                event_id,
                status,
                message,
            } => Self::ok(**event_id, status, message),
            RelayMessageEnum::Auth { challenge } => Self::auth(challenge),
            RelayMessageEnum::Count {
                subscription_id,
                count,
            } => Self::count(SubscriptionId::new(subscription_id), count as usize),
            RelayMessageEnum::NegMsg {
                subscription_id,
                message,
            } => Self::NegMsg {
                subscription_id: Cow::Owned(SubscriptionId::new(subscription_id)),
                message: Cow::Owned(message),
            },
            RelayMessageEnum::NegErr {
                subscription_id,
                message,
            } => Self::NegErr {
                subscription_id: Cow::Owned(SubscriptionId::new(subscription_id)),
                message: Cow::Owned(message),
            },
        }
    }
}

#[derive(Debug, PartialEq, Eq, Hash, Object)]
#[uniffi::export(Debug, Eq, Hash)]
pub struct RelayMessage {
    inner: message::RelayMessage<'static>,
}

impl From<message::RelayMessage<'static>> for RelayMessage {
    fn from(inner: message::RelayMessage<'static>) -> Self {
        Self { inner }
    }
}

#[uniffi::export]
impl RelayMessage {
    /// Create new `EVENT` message
    #[uniffi::constructor]
    pub fn event(subscription_id: &str, event: &Event) -> Self {
        Self {
            inner: message::RelayMessage::event(
                SubscriptionId::new(subscription_id),
                event.deref().clone(),
            ),
        }
    }

    /// Create new `NOTICE` message
    #[uniffi::constructor]
    pub fn notice(message: &str) -> Self {
        Self {
            inner: message::RelayMessage::notice(message),
        }
    }

    /// Create new `CLOSED` message
    #[uniffi::constructor]
    pub fn closed(subscription_id: &str, message: &str) -> Self {
        Self {
            inner: message::RelayMessage::closed(SubscriptionId::new(subscription_id), message),
        }
    }

    /// Create new `EOSE` message
    #[uniffi::constructor]
    pub fn eose(subscription_id: &str) -> Self {
        Self {
            inner: message::RelayMessage::eose(SubscriptionId::new(subscription_id)),
        }
    }

    /// Create new `OK` message
    #[uniffi::constructor]
    pub fn ok(event_id: &EventId, status: bool, message: &str) -> Self {
        Self {
            inner: message::RelayMessage::ok(**event_id, status, message),
        }
    }

    /// Create new `AUTH` message
    #[uniffi::constructor]
    pub fn auth(challenge: &str) -> Self {
        Self {
            inner: message::RelayMessage::auth(challenge),
        }
    }

    /// Create new `EVENT` message
    #[uniffi::constructor]
    pub fn count(subscription_id: &str, count: f64) -> Self {
        Self {
            inner: message::RelayMessage::count(
                SubscriptionId::new(subscription_id),
                count as usize,
            ),
        }
    }

    /// Deserialize `RelayMessage` from JSON string
    ///
    /// **This method NOT verify the event signature!**
    #[uniffi::constructor]
    pub fn from_json(json: &str) -> Result<Self> {
        Ok(Self {
            inner: message::RelayMessage::from_json(json)?,
        })
    }

    /// Convert `RelayMessageEnum` to `RelayMessage`
    #[uniffi::constructor]
    pub fn from_enum(e: RelayMessageEnum) -> Self {
        Self { inner: e.into() }
    }

    pub fn as_json(&self) -> Result<String> {
        Ok(self.inner.try_as_json()?)
    }

    /// Clone `RelayMessage` and convert it to `RelayMessageEnum`
    pub fn as_enum(&self) -> RelayMessageEnum {
        self.inner.clone().into()
    }
}
