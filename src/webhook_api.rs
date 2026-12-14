use reqwest::Client;

async fn send_webhook(webhook_url: String, message: String) -> Result<(), reqwest::Error> {
    let client = Client::new();

    client
        .post(webhook_url)
        .json(&serde_json::json!({
            "content": message
        }))
        .send()
        .await?
        .error_for_status()?;

    Ok(())
}

pub fn send_webhook_background(webhook_url: String, message: String) {
    tokio::spawn(async move {
        if let Err(e) = send_webhook(webhook_url, message).await {println!("something went wrong! {}", e)}
    });
}