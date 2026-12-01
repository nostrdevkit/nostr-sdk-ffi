// Copyright (c) 2022-2023 Yuki Kishimoto
// Copyright (c) 2023-2025 Rust Nostr Developers
// Distributed under the MIT software license

use std::ops::Deref;
use std::sync::Arc;

use nostr_connect::client;
use uniffi::Object;

mod builder;

use crate::client::Client;
use crate::error::Result;
use crate::protocol::key::Keys;
use crate::protocol::nips::nip46::NostrConnectUri;
use crate::protocol::signer::{AsyncNostrSigner, export_async_nostr_signer};
use crate::protocol::types::RelayUrl;

#[derive(Object)]
pub struct NostrConnect {
    inner: client::NostrConnect,
}

impl Deref for NostrConnect {
    type Target = client::NostrConnect;

    fn deref(&self) -> &Self::Target {
        &self.inner
    }
}

impl From<client::NostrConnect> for NostrConnect {
    fn from(inner: client::NostrConnect) -> Self {
        Self { inner }
    }
}

#[uniffi::export(async_runtime = "tokio")]
impl NostrConnect {
    /// Construct Nostr Connect client
    #[uniffi::constructor]
    pub fn new(uri: &NostrConnectUri, keys: &Keys) -> Result<Self> {
        Ok(Self {
            inner: client::NostrConnect::new(uri.deref().clone(), keys.deref().clone())?,
        })
    }

    /// Get the inner nostr client
    #[inline]
    pub fn client(&self) -> Client {
        self.inner.client().clone().into()
    }

    /// Get signer relays
    pub fn relays(&self) -> Vec<Arc<RelayUrl>> {
        self.inner
            .relays()
            .iter()
            .cloned()
            .map(|u| Arc::new(u.into()))
            .collect()
    }

    /// Get `bunker` URI
    pub async fn bunker_uri(&self) -> Result<NostrConnectUri> {
        Ok(self.inner.bunker_uri().await?.into())
    }
}

export_async_nostr_signer!(NostrConnect, |signer| &signer.inner);
