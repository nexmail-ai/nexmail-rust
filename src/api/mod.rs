//! API client and types for the NEXMAIL API
//!
//! This module contains all the API definitions including request/response types
//! and client implementations for interacting with the API.
//!
//! ## Modules
//!
//! - [`resources`] - Service clients and endpoints
//! - [`types`] - Request, response, and model types

pub mod resources;
pub mod types;

pub use resources::{
    BrandsClient, EspClient, EventsClient, KnowledgeClient, ListsClient, MediaClient,
    MessagesClient, Nexmail, PrivacyRequestsClient, ProductsClient, ProfilesClient,
    SendingDomainsClient, TemplatesClient, TicketsClient, UsersClient, WebhooksClient,
};
pub use types::*;
