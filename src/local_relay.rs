use std::borrow::Cow;
use std::fmt;
use std::future::Future;
use std::net::IpAddr;
use std::ops::Deref;
use std::pin::Pin;
use std::str::FromStr;
use std::sync::Arc;

use nostr::{event, filter};
use nostr_sdk::local_relay;
use uniffi::{Enum, Object, Record};

use crate::database::{NostrDatabase, into_nostr_database};
use crate::error::Result;
use crate::net::SocketAddr;
use crate::protocol::event::Event;
use crate::protocol::filter::Filter;
use crate::protocol::key::PublicKey;
use crate::protocol::message::MachineReadablePrefix;
use crate::protocol::types::RelayUrl;

/// Rate limit
#[derive(Record)]
pub struct RateLimit {
    /// Max active REQs
    pub max_reqs: u64,
    /// Max events per minutes
    pub notes_per_minute: u32,
}

impl From<RateLimit> for local_relay::RateLimit {
    fn from(rate_limit: RateLimit) -> Self {
        Self {
            max_reqs: rate_limit.max_reqs as usize,
            notes_per_minute: rate_limit.notes_per_minute,
        }
    }
}

/// Generic plugin policy response
#[derive(Enum)]
pub enum WritePolicyResult {
    /// Policy enforces that the event/query should be accepted
    Accept,
    /// Policy enforces that the event/query should be rejected
    Reject {
        prefix: MachineReadablePrefix,
        /// The rejection message to be sent.
        message: String,
        /// Indicates whether the operation was successful.
        status: bool,
    },
}

impl From<WritePolicyResult> for local_relay::WritePolicyResult {
    fn from(policy_result: WritePolicyResult) -> Self {
        match policy_result {
            WritePolicyResult::Accept => Self::Accept,
            WritePolicyResult::Reject {
                prefix,
                message,
                status,
            } => Self::Reject {
                prefix: prefix.into(),
                message: Cow::Owned(message),
                status,
            },
        }
    }
}

#[derive(Record)]
pub struct LocalRelayPolicyContext {
    /// The peer socket addr
    pub addr: Arc<SocketAddr>,
    /// The authenticated public key
    ///
    /// It's null if isn't authenticated
    pub authenticated_public_key: Option<Arc<PublicKey>>,
}

impl From<local_relay::PolicyContext<'_>> for LocalRelayPolicyContext {
    fn from(ctx: local_relay::PolicyContext<'_>) -> Self {
        Self {
            addr: Arc::new((*ctx.addr()).into()),
            authenticated_public_key: ctx
                .authenticated_public_key()
                .copied()
                .map(|p| Arc::new(p.into())),
        }
    }
}

/// Custom policy for accepting events into the relay database
#[uniffi::export(with_foreign)]
#[async_trait::async_trait]
pub trait WritePolicy: Send + Sync {
    /// Check if the policy should accept an event
    async fn admit_event(
        &self,
        event: Arc<Event>,
        ctx: LocalRelayPolicyContext,
    ) -> WritePolicyResult;
}

struct WritePolicyAdapter(Arc<dyn WritePolicy>);

impl fmt::Debug for WritePolicyAdapter {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("WritePolicyAdapter").finish()
    }
}

impl local_relay::WritePolicy for WritePolicyAdapter {
    fn admit_event<'a>(
        &'a self,
        event: &'a event::Event,
        ctx: local_relay::PolicyContext<'a>,
    ) -> Pin<Box<dyn Future<Output = local_relay::WritePolicyResult> + Send + 'a>> {
        Box::pin(async move {
            self.0
                .admit_event(Arc::new(event.clone().into()), ctx.into())
                .await
                .into()
        })
    }
}

/// Query policy result
#[derive(Enum)]
pub enum QueryPolicyResult {
    /// Accept the query
    Accept,
    /// Reject the query
    Reject {
        /// The reject message prefix.
        prefix: MachineReadablePrefix,
        /// The reject message.
        message: String,
    },
}

impl From<QueryPolicyResult> for local_relay::QueryPolicyResult {
    fn from(policy_result: QueryPolicyResult) -> Self {
        match policy_result {
            QueryPolicyResult::Accept => Self::Accept,
            QueryPolicyResult::Reject { prefix, message } => Self::Reject {
                prefix: prefix.into(),
                message: Cow::Owned(message),
            },
        }
    }
}

/// Filters REQ's to the internal relay database
#[uniffi::export(with_foreign)]
#[async_trait::async_trait]
pub trait QueryPolicy: Send + Sync {
    /// Check if the policy should accept a query
    async fn admit_query(
        &self,
        query: Arc<Filter>,
        ctx: LocalRelayPolicyContext,
    ) -> QueryPolicyResult;
}

struct QueryPolicyAdapter(Arc<dyn QueryPolicy>);

impl fmt::Debug for QueryPolicyAdapter {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("QueryPolicyAdapter").finish()
    }
}

impl local_relay::QueryPolicy for QueryPolicyAdapter {
    fn admit_query<'a>(
        &'a self,
        query: &'a mut filter::Filter,
        ctx: local_relay::PolicyContext<'a>,
    ) -> Pin<Box<dyn Future<Output = local_relay::QueryPolicyResult> + Send + 'a>> {
        Box::pin(async move {
            self.0
                .admit_query(Arc::new(query.clone().into()), ctx.into())
                .await
                .into()
        })
    }
}

/// NIP42 mode
#[derive(Enum)]
pub enum LocalRelayBuilderNip42Mode {
    /// Never require authentication
    ///
    /// Policies ask for it by rejecting with "auth-required" machine-readable prefix
    OnDemand,
    /// Require authentication for writing
    Write,
    /// Require authentication for reading
    Read,
    /// Always require authentication
    ReadAndWrite,
}

impl From<LocalRelayBuilderNip42Mode> for local_relay::LocalRelayBuilderNip42Mode {
    fn from(mode: LocalRelayBuilderNip42Mode) -> Self {
        match mode {
            LocalRelayBuilderNip42Mode::OnDemand => Self::OnDemand,
            LocalRelayBuilderNip42Mode::Write => Self::Write,
            LocalRelayBuilderNip42Mode::Read => Self::Read,
            LocalRelayBuilderNip42Mode::ReadAndWrite => Self::ReadAndWrite,
        }
    }
}

/// NIP42 options
#[derive(Record)]
pub struct LocalRelayBuilderNip42 {
    /// Mode
    pub mode: LocalRelayBuilderNip42Mode,

    pub relay_url: Option<Arc<RelayUrl>>,
}

impl From<LocalRelayBuilderNip42> for local_relay::LocalRelayBuilderNip42 {
    fn from(value: LocalRelayBuilderNip42) -> Self {
        Self {
            mode: value.mode.into(),
            relay_url: value.relay_url.map(|r| r.as_ref().deref().clone()),
        }
    }
}

/// Relay builder
#[derive(Clone, Default, Object)]
pub struct LocalRelayBuilder {
    inner: local_relay::LocalRelayBuilder,
}

impl Deref for LocalRelayBuilder {
    type Target = local_relay::LocalRelayBuilder;

    fn deref(&self) -> &Self::Target {
        &self.inner
    }
}

#[uniffi::export]
impl LocalRelayBuilder {
    /// Construct new default relay builder
    #[uniffi::constructor]
    pub fn new() -> Self {
        Self::default()
    }

    /// Set IP address
    pub fn addr(&self, ip_addr: &str) -> Result<Self> {
        let ip = IpAddr::from_str(ip_addr)?;
        let mut builder = self.clone();
        builder.inner = builder.inner.addr(ip);
        Ok(builder)
    }

    /// Set port
    pub fn port(&self, port: u16) -> Self {
        let mut builder = self.clone();
        builder.inner = builder.inner.port(port);
        builder
    }

    /// Set database
    pub fn database(&self, database: Arc<dyn NostrDatabase>) -> Self {
        let mut builder = self.clone();
        builder.inner = builder.inner.database(into_nostr_database(database));
        builder
    }

    /// Set rate limit
    pub fn rate_limit(&self, limit: RateLimit) -> Self {
        let mut builder = self.clone();
        builder.inner = builder.inner.rate_limit(limit.into());
        builder
    }

    /// Require NIP42 authentication
    pub fn nip42(&self, opts: LocalRelayBuilderNip42) -> Self {
        let mut builder = self.clone();
        builder.inner = builder.inner.nip42(opts.into());
        builder
    }

    /// Set number of max connections allowed
    pub fn max_connections(&self, max: u64) -> Self {
        let mut builder = self.clone();
        builder.inner = builder.inner.max_connections(max as usize);
        builder
    }

    /// Sets the maximum subscription ID length. Defaults 250.
    pub fn max_subid_length(&self, max: u64) -> Self {
        let mut builder = self.clone();
        builder.inner = builder.inner.max_subid_length(max as usize);
        builder
    }

    /// Sets the maximum limit for the filter. Defaults to 500
    pub fn max_filter_limit(&self, max: u64) -> Self {
        let mut builder = self.clone();
        builder.inner = builder.inner.max_filter_limit(max as usize);
        builder
    }

    /// If enabled, NIP-42 will be used for DMs, returning GiftWrap events for
    /// the mentioned public key only.
    pub fn auth_dm(&self, enable: bool) -> Self {
        let mut builder = self.clone();
        builder.inner = builder.inner.auth_dm(enable);
        builder
    }

    /// Sets the minimum Proof of Work difficulty.
    ///
    /// Only values greater than zero are accepted!
    pub fn min_pow(&self, difficulty: u8) -> Self {
        let mut builder = self.clone();
        builder.inner = builder.inner.min_pow(difficulty);
        builder
    }

    /// Add a write policy plugin
    pub fn write_policy(&self, policy: Arc<dyn WritePolicy>) -> Self {
        let mut builder = self.clone();
        let adapter = WritePolicyAdapter(policy);
        builder.inner = builder.inner.write_policy(adapter);
        builder
    }

    /// Add a query policy plugin
    pub fn query_policy(&self, policy: Arc<dyn QueryPolicy>) -> Self {
        let mut builder = self.clone();
        let adapter = QueryPolicyAdapter(policy);
        builder.inner = builder.inner.query_policy(adapter);
        builder
    }

    /// Build the local relay
    pub fn build(&self) -> LocalRelay {
        self.inner.clone().build().into()
    }
}

/// A local nostr relay
///
/// This is automatically shutdown when all instances/clones are dropped!
#[derive(Object)]
pub struct LocalRelay {
    inner: local_relay::LocalRelay,
}

impl From<local_relay::LocalRelay> for LocalRelay {
    fn from(inner: local_relay::LocalRelay) -> Self {
        Self { inner }
    }
}

#[uniffi::export(async_runtime = "tokio")]
impl LocalRelay {
    /// Create a new local relay with the default configuration.
    ///
    /// Use LocalRelayBuilder to customize it!
    #[uniffi::constructor]
    pub fn new() -> Self {
        Self {
            inner: local_relay::LocalRelay::new(),
        }
    }

    /// Run the local relay
    pub async fn run(&self) -> Result<()> {
        self.inner.run().await?;
        Ok(())
    }

    /// Get url
    #[inline]
    pub async fn url(&self) -> RelayUrl {
        self.inner.url().await.into()
    }

    /// Send event to subscribers
    ///
    /// Return `true` if the event is successfully sent.
    ///
    /// This method doesn't save the event into the database!
    /// It's intended to be used ONLY when the database is shared with other apps (i.e. with the nostr-sdk `Client`).
    pub fn notify_event(&self, event: &Event) -> bool {
        self.inner.notify_event(event.deref().clone())
    }

    /// Shutdown relay
    #[inline]
    pub fn shutdown(&self) {
        self.inner.shutdown();
    }
}
