use nexmail::prelude::*;
use nexmail::{webhook, ApiError};

async fn get(url: String) -> serde_json::Value { reqwest::get(url).await.unwrap().json().await.unwrap() }

#[tokio::test]
async fn against_mock() {
    let base = std::env::var("MOCK").unwrap();
    let nx = nexmail::ApiClientBuilder::new(&base).token("nxm_test").custom_header("X-Run", "rust").build().unwrap();
    let mut ids = std::collections::HashSet::new();
    let mut n = 0;
    loop {
        let page = nx.brands.list(&BrandsListQueryRequest { limit: Some(50), offset: Some(n) }, None).await.unwrap();
        for b in page.data { ids.insert(b.id); n += 1; }
        if !page.has_more { break; }
    }
    assert_eq!((n, ids.len()), (120, 120));
    let msg = SendMessage {
        to: SendMessageTo::MessageTo(MessageTo { email: Some("a@example.com".into()), ..Default::default() }),
        email: Some(MessageEmail { subject: Some("Hi".into()), text: Some("Hello".into()), ..Default::default() }),
        push: None, deliver: None, tags: None, sensitive: None,
    };
    let key = RequestOptions::new().additional_header("Idempotency-Key", "k1");
    assert_eq!(nx.messages.send("ok", &msg, Some(key)).await.unwrap().data.id, "s1");
    assert!(nx.messages.send("down", &msg, None).await.is_err());
    assert_eq!(nx.brands.get("flaky", None).await.unwrap().data.id, "b0");
    assert!(matches!(nx.brands.get("none", None).await, Err(ApiError::NotFoundError { .. }) | Err(ApiError::Http { status: 404, .. })));
    assert!(nx.users.get("ok", "a/b ?c", None).await.is_err());
    let log = get(format!("{base}/_log?run=rust")).await;
    let at = |p: &str| log.as_array().unwrap().iter().filter(|l| l["path"].as_str().unwrap().ends_with(p)).cloned().collect::<Vec<_>>();
    assert_eq!((at("/down/messages").len(), at("/flaky").len(), at("/ok/users/a%2Fb%20%3Fc").len()), (1, 2, 1), "{log}");
    let sent = &at("/ok/messages")[0];
    assert_eq!(sent["key"], "k1");
    assert_eq!(serde_json::from_str::<serde_json::Value>(sent["body"].as_str().unwrap()).unwrap(), serde_json::json!({"to":{"email":"a@example.com"},"email":{"subject":"Hi","text":"Hello"}}));
    let w = get(format!("{base}/_webhook")).await;
    let (body, good, old) = (w["body"].as_str().unwrap(), w["good"].as_str().unwrap(), w["old"].as_str().unwrap());
    assert_eq!(webhook::verify(body.as_bytes(), good, "whsec_test").unwrap()["data"]["to"], "Zoë ☕");
    for (b, s, k) in [("{}", good, "whsec_test"), (body, old, "whsec_test"), (body, good, "whsec_no"), (body, "", "whsec_test"), (body, good, "")] {
        assert!(webhook::verify(b.as_bytes(), s, k).is_err());
    }
    // The real API, over HTTPS.
    let real = Nexmail::new(ClientConfig { token: Some("nxm_invalid".into()), ..Default::default() }).unwrap();
    let e = real.brands.list(&BrandsListQueryRequest::default(), None).await.unwrap_err();
    assert!(matches!(e, ApiError::UnauthorizedError { .. }), "{e}");
}
