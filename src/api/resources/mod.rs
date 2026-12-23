//! Service clients and API endpoints
//!
//! This module contains client implementations for:
//!
//! - **Brands**
//! - **Knowledge**
//! - **Products**
//! - **Templates**
//! - **Tickets**
//! - **Media**
//! - **Esp**
//! - **Webhooks**
//! - **Users**
//! - **Profiles**
//! - **PrivacyRequests**
//! - **Lists**
//! - **Events**
//! - **SendingDomains**
//! - **Messages**

use crate::{ApiError, ClientConfig};

pub mod brands;
pub mod esp;
pub mod events;
pub mod knowledge;
pub mod lists;
pub mod media;
pub mod messages;
pub mod privacy_requests;
pub mod products;
pub mod profiles;
pub mod sending_domains;
pub mod templates;
pub mod tickets;
pub mod users;
pub mod webhooks;
pub struct Nexmail {
    pub config: ClientConfig,
    pub brands: BrandsClient,
    pub knowledge: KnowledgeClient,
    pub products: ProductsClient,
    pub templates: TemplatesClient,
    pub tickets: TicketsClient,
    pub media: MediaClient,
    pub esp: EspClient,
    pub webhooks: WebhooksClient,
    pub users: UsersClient,
    pub profiles: ProfilesClient,
    pub privacy_requests: PrivacyRequestsClient,
    pub lists: ListsClient,
    pub events: EventsClient,
    pub sending_domains: SendingDomainsClient,
    pub messages: MessagesClient,
}

impl Nexmail {
    pub fn new(config: ClientConfig) -> Result<Self, ApiError> {
        Ok(Self {
            config: config.clone(),
            brands: BrandsClient::new(config.clone())?,
            knowledge: KnowledgeClient::new(config.clone())?,
            products: ProductsClient::new(config.clone())?,
            templates: TemplatesClient::new(config.clone())?,
            tickets: TicketsClient::new(config.clone())?,
            media: MediaClient::new(config.clone())?,
            esp: EspClient::new(config.clone())?,
            webhooks: WebhooksClient::new(config.clone())?,
            users: UsersClient::new(config.clone())?,
            profiles: ProfilesClient::new(config.clone())?,
            privacy_requests: PrivacyRequestsClient::new(config.clone())?,
            lists: ListsClient::new(config.clone())?,
            events: EventsClient::new(config.clone())?,
            sending_domains: SendingDomainsClient::new(config.clone())?,
            messages: MessagesClient::new(config.clone())?,
        })
    }
}

pub use brands::BrandsClient;
pub use esp::EspClient;
pub use events::EventsClient;
pub use knowledge::KnowledgeClient;
pub use lists::ListsClient;
pub use media::MediaClient;
pub use messages::MessagesClient;
pub use privacy_requests::PrivacyRequestsClient;
pub use products::ProductsClient;
pub use profiles::ProfilesClient;
pub use sending_domains::SendingDomainsClient;
pub use templates::TemplatesClient;
pub use tickets::TicketsClient;
pub use users::UsersClient;
pub use webhooks::WebhooksClient;
