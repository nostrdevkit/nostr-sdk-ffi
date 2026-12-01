use std::ops::Deref;
use std::time::Duration;

use nostr_connect::builder;
use uniffi::Object;

use super::NostrConnect;
use crate::client::Client;
use crate::error::Result;
use crate::protocol::key::Keys;
use crate::protocol::nips::nip46::NostrConnectUri;

#[derive(Clone, Object)]
pub struct NostrConnectBuilder {
    inner: builder::NostrConnectBuilder,
}

impl From<builder::NostrConnectBuilder> for NostrConnectBuilder {
    fn from(inner: builder::NostrConnectBuilder) -> Self {
        Self { inner }
    }
}

#[uniffi::export]
impl NostrConnectBuilder {
    /// Construct a new Nostr Wallet Connect client builder.
    #[uniffi::constructor]
    pub fn new(uri: &NostrConnectUri, keys: &Keys) -> Self {
        Self {
            inner: builder::NostrConnectBuilder::new(uri.deref().clone(), keys.deref().clone()),
        }
    }

    /// Set default requests timeout (default: 10 secs)
    #[inline]
    pub fn timeout(&self, timeout: Duration) -> Self {
        let mut builder = self.clone();
        builder.inner = builder.inner.timeout(timeout);
        builder
    }

    /// Set a custom nostr client
    pub fn client(&self, client: &Client) -> Self {
        let mut builder = self.clone();
        builder.inner = builder.inner.client(client.deref().clone());
        builder
    }

    /// Build [`NostrConnect`] client.
    #[inline]
    pub fn build(&self) -> Result<NostrConnect> {
        let builder = self.inner.clone();
        Ok(builder.build()?.into())
    }
}
