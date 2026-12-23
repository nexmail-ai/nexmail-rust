# nexmail for Rust

Generated from the [nexmail API](https://api.nexmail.ai/public/docs). Every method is in [reference.md](reference.md).

```sh
cargo add nexmail
```

```rust
use nexmail::prelude::*;

let nx = Nexmail::new(ClientConfig {
    token: std::env::var("NEXMAIL_API_KEY").ok(),
    ..Default::default()
})?;

let receipt = SendMessage {
    to: SendMessageTo::MessageTo(MessageTo { email: Some("ana@example.com".into()), ..Default::default() }),
    email: Some(MessageEmail {
        subject: Some("Your receipt".into()),
        html: Some("<p>Thank you!</p>".into()),
        ..Default::default()
    }),
    push: None,
    deliver: None,
    tags: None,
    sensitive: None,
};
let once = RequestOptions::new().additional_header("Idempotency-Key", "receipt-1042");
nx.messages.send("your-brand-id", &receipt, Some(once)).await?;
```

Lists return one page. Ask for the next with `offset` while `has_more` is true.

## Webhooks

A delivery is refused when it is more than five minutes old. The same one can arrive twice, so skip an `id` you have seen.

```rust
// An error means nexmail did not send it. Pass the body as it arrived, not parsed.
let event = nexmail::webhook::verify(&body, signature_header, &secret)?;
```

## Retries

Reads are retried twice on a timeout, 408, 429 or 5xx. **POSTs are never retried for you**, so a
message cannot go out twice. To repeat one safely, send the same idempotency key again.
