// Copyright (c) 2022-2023 Yuki Kishimoto
// Copyright (c) 2023-2025 Rust Nostr Developers
// Distributed under the MIT software license

use std::pin::Pin;
use std::sync::Arc;

use futures_util::{Stream, StreamExt};
use nostr::event;
use nostr_sdk::error;
use tokio::sync::Mutex;
use uniffi::{Object, Record};

use crate::protocol::event::Event;

#[derive(Record)]
pub struct RelayEventStreamItem {
    pub event: Option<Arc<Event>>,
    pub error: Option<String>,
}

impl From<Result<event::Event, error::Error>> for RelayEventStreamItem {
    fn from(result: Result<event::Event, error::Error>) -> Self {
        let (event, error) = match result {
            Ok(event) => (Some(Arc::new(event.into())), None),
            Err(err) => (None, Some(err.to_string())),
        };

        Self { event, error }
    }
}

#[derive(Object)]
#[allow(clippy::type_complexity)]
pub struct RelayEventStream {
    stream: Mutex<Pin<Box<dyn Stream<Item = Result<event::Event, error::Error>> + Send>>>,
}

impl From<Pin<Box<dyn Stream<Item = Result<event::Event, error::Error>> + Send>>>
    for RelayEventStream
{
    fn from(
        stream: Pin<Box<dyn Stream<Item = Result<event::Event, error::Error>> + Send>>,
    ) -> Self {
        Self {
            stream: Mutex::new(stream),
        }
    }
}

#[uniffi::export(async_runtime = "tokio")]
impl RelayEventStream {
    /// Consumes the next item from the stream.
    ///
    /// Returns null if the stream is terminated.
    pub async fn next(&self) -> Option<RelayEventStreamItem> {
        let mut stream = self.stream.lock().await;
        let item: Result<event::Event, error::Error> = stream.next().await?;
        Some(item.into())
    }
}
