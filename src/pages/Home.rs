use crate::components::Chat::Chat;
use crate::components::Page::Page;
use crate::components::TextInput::TextInput;
use crate::model::conversation::{Conversation, Message};
use futures::stream::SplitSink;
use futures::{SinkExt, StreamExt};
use gloo_net::websocket::futures::WebSocket;
use gloo_net::websocket::Message::Text as Txt;
use leptos::prelude::*;
use leptos::reactive::spawn_local;
use std::sync::{Arc, Mutex};

/// Renders the home page of your application.
#[component]
pub fn Home() -> impl IntoView {
    // Set up dark mode state
    let (dark_mode, _) = signal(true);
    provide_context(dark_mode);

    // Initialize conversation
    let (conversation, set_conversation) = signal(Conversation::new());

    // Set up WebSocket connection
    // let location = window().location();
    // let host = location
    //     .host()
    //     .unwrap_or_else(|_| String::from("localhost:3000"));
    // let protocol = if location.protocol().unwrap_or_default() == "https:" {
    //     "wss"
    // } else {
    //     "ws"
    // };
    // let ws_url = format!("{}://{}/ws", protocol, host);

    // // Create a WebSocket client
    // let ws = ClientWebSocket::new(ws_url);

    // // Create an action to send messages
    // let send = create_action(move |new_message: &String| {
    //     let message_text = new_message.to_string();

    //     // Add user message to conversation
    //     set_conversation.update(|conv| {
    //         conv.messages.push(Message {
    //             user: true,
    //             text: message_text.clone(),
    //         });

    //         // Add an empty model message that will be filled progressively
    //         conv.messages.push(Message {
    //             user: false,
    //             text: String::new(),
    //         });
    //     });

    //     // Send the message through WebSocket
    //     let ws_clone = ws.clone();
    //     async move {
    //         match ws_clone.send_text(&message_text).await {
    //             Ok(_) => log::debug!("Message sent successfully"),
    //             Err(e) => log::error!("Failed to send message: {:?}", e),
    //         }

    //         // Return the message (needed for action type)
    //         message_text
    //     }
    // });

    // // Handle incoming WebSocket messages
    // let on_message = move |msg: String| {
    //     // If this is the initial "thinking" message, replace the empty assistant message
    //     if msg == "Assistant is thinking..." {
    //         set_conversation.update(|conv| {
    //             if let Some(last_message) = conv.messages.last_mut() {
    //                 if !last_message.user {
    //                     last_message.text = msg;
    //                 }
    //             }
    //         });
    //         return;
    //     }

    //     // Otherwise update the assistant's response
    //     set_conversation.update(|conv| {
    //         if let Some(last_message) = conv.messages.last_mut() {
    //             if !last_message.user {
    //                 last_message.text = msg;
    //             }
    //         }
    //     });
    // };

    // // Set up WebSocket event handlers
    // ws.set_on_message(on_message);
    // ws.set_on_open(move || {
    //     log::info!("WebSocket connection established");
    // });
    // ws.set_on_close(move || {
    //     log::warn!("WebSocket connection closed");
    // });
    // ws.set_on_error(move |e| {
    //     log::error!("WebSocket error: {:?}", e);
    // });

    // // Connect to the WebSocket server
    // spawn_local(async move {
    //     match ws.connect().await {
    //         Ok(_) => log::info!("WebSocket connected successfully"),
    //         Err(e) => log::error!("Failed to connect to WebSocket: {:?}", e),
    //     }
    // });

    view! {
        <Page>
            <Chat conversation />
            <TextInput />
        </Page>
    }
}
