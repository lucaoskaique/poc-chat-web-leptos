#[cfg(feature = "ssr")]
use actix_web::{web, Error, HttpRequest, HttpResponse};
#[cfg(feature = "ssr")]
use actix_ws::Message as WsMessage;
#[cfg(feature = "ssr")]
use futures::stream::StreamExt;
#[cfg(feature = "ssr")]
use serde::{Deserialize, Serialize};
#[cfg(feature = "ssr")]
use std::sync::Arc;

#[cfg(feature = "ssr")]
#[derive(Serialize)]
struct ChatRequest {
    model: String,
    messages: Vec<ChatMessage>,
    temperature: f32,
    max_tokens: Option<u32>,
}

#[cfg(feature = "ssr")]
#[derive(Serialize, Deserialize, Clone)]
struct ChatMessage {
    role: String,
    content: String,
}

#[cfg(feature = "ssr")]
#[derive(Deserialize)]
struct ChatResponse {
    choices: Vec<ChatChoice>,
}

#[cfg(feature = "ssr")]
#[derive(Deserialize)]
struct ChatChoice {
    message: ChatMessage,
}

#[cfg(feature = "ssr")]
pub async fn ws(req: HttpRequest, body: web::Payload) -> Result<HttpResponse, Error> {
    let (response, session, mut msg_stream) = actix_ws::handle(&req, body)?;

    use tokio::sync::mpsc;
    let (send_inference, mut receive_inference) = mpsc::channel(100);

    let sess = Arc::new(tokio::sync::Mutex::new(session));
    let sess_cloned = sess.clone();

    actix_rt::spawn(async move {
        let api_key =
            std::env::var("OPENAI_API_KEY").unwrap_or_else(|_| "your_openai_api_key".to_string());

        while let Some(Ok(msg)) = msg_stream.next().await {
            match msg {
                WsMessage::Ping(bytes) => {
                    let res = sess_cloned.lock().await.pong(&bytes).await;
                    if res.is_err() {
                        return;
                    }
                }
                WsMessage::Text(text) => {
                    let user_message = text.to_string();
                    let api_key_clone = api_key.clone();
                    let send_inference_clone = send_inference.clone();

                    actix_rt::spawn(async move {
                        let messages = vec![ChatMessage {
                            role: "user".to_string(),
                            content: user_message,
                        }];

                        let client = reqwest::Client::new();
                        let request = ChatRequest {
                            model: "gpt-3.5-turbo".to_string(),
                            messages,
                            temperature: 0.7,
                            max_tokens: Some(1024),
                        };

                        let response = client
                            .post("https://api.openai.com/v1/chat/completions")
                            .header("Authorization", format!("Bearer {}", api_key_clone))
                            .header("Content-Type", "application/json")
                            .json(&request)
                            .send()
                            .await;

                        match response {
                            Ok(res) => {
                                if res.status().is_success() {
                                    if let Ok(chat_response) = res.json::<ChatResponse>().await {
                                        if let Some(choice) = chat_response.choices.first() {
                                            let content = choice.message.content.clone();
                                            let _ = send_inference_clone.send(content).await;
                                        }
                                    }
                                } else {
                                    let _ = send_inference_clone
                                        .send(
                                            "Sorry, there was an error processing your request."
                                                .to_string(),
                                        )
                                        .await;
                                }
                            }
                            Err(_) => {
                                let _ = send_inference_clone
                                    .send("Failed to connect to OpenAI API.".to_string())
                                    .await;
                            }
                        }
                    });
                }
                _ => break,
            }
        }
    });

    // Spawn a task to forward messages from the inference channel to the WebSocket
    actix_rt::spawn(async move {
        while let Some(message) = receive_inference.recv().await {
            if let Err(_) = sess.lock().await.text(message).await {
                break;
            }
        }
    });

    Ok(response)
}
