//! Checks that a webhook came from nexmail.

use hmac::{Hmac, Mac};
use sha2::Sha256;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

/// How old a delivery may be.
pub const TOLERANCE: Duration = Duration::from_secs(300);

#[derive(Debug, thiserror::Error)]
pub enum WebhookError {
    #[error("the delivery was not signed by nexmail with this secret, or is too old")]
    Signature,
    #[error("the body is not JSON: {0}")]
    Body(#[from] serde_json::Error),
}

/// Checks a webhook's signature and returns the event.
///
/// `raw_body` is the body exactly as it arrived, `signature` is the `NexMail-Signature` header and
/// `secret` is the endpoint's signing secret (`whsec_...`).
pub fn verify(
    raw_body: &[u8],
    signature: &str,
    secret: &str,
) -> Result<serde_json::Value, WebhookError> {
    let (stamp, given) = signature
        .strip_prefix("t=")
        .and_then(|s| s.split_once(",v1="))
        .ok_or(WebhookError::Signature)?;
    let seconds: u64 = stamp.parse().map_err(|_| WebhookError::Signature)?;
    if secret.is_empty() || given.len() != 64 || !given.is_ascii() {
        return Err(WebhookError::Signature);
    }
    let sum = (0..64)
        .step_by(2)
        .map(|i| u8::from_str_radix(&given[i..i + 2], 16))
        .collect::<Result<Vec<u8>, _>>()
        .map_err(|_| WebhookError::Signature)?;
    let mut mac =
        Hmac::<Sha256>::new_from_slice(secret.as_bytes()).map_err(|_| WebhookError::Signature)?;
    mac.update(stamp.as_bytes());
    mac.update(b".");
    mac.update(raw_body);
    mac.verify_slice(&sum)
        .map_err(|_| WebhookError::Signature)?;
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs());
    if now.abs_diff(seconds) > TOLERANCE.as_secs() {
        return Err(WebhookError::Signature);
    }
    Ok(serde_json::from_slice(raw_body)?)
}
