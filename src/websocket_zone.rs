use std::mem::{self, MaybeUninit};

use tokio::time::{Duration, Instant};

use dioxus::{fullstack::{CborEncoding, WebSocketOptions, Websocket, use_websocket}, prelude::*};
use futures_util::{SinkExt, StreamExt};
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
enum ClientMessage {
    Message(String),
    Ping
}

#[derive(Serialize, Deserialize)]
enum ServerMessage {
    Message(String),
    Ping,
    PingInfo(u32, u32)
}

#[component]
pub fn WebSocketZone() -> Element {
    let mut socket = use_websocket(|| websocket_test(WebSocketOptions::new()));
    let mut lastmessage = use_signal(||Option::<String>::None);
    let mut current_ping = use_signal(|| 0);
    let mut median_ping = use_signal(|| 0);
    
    use_future(move || async move {
        while let Ok(msg) = socket.recv().await {
            match msg {
                ServerMessage::Message(msg) => {
                    tracing::info!("{msg}");
                    lastmessage.set(Some(msg));
                }
                ServerMessage::Ping => {
                    tracing::info!("recieved ping");
                    _ = socket.send(ClientMessage::Ping).await;
                }
                ServerMessage::PingInfo(time, m_ping) => {
                    current_ping.set(time);
                    median_ping.set(m_ping)
                }
            }
        }
    });
    
    let mut text = use_signal(|| String::new());

    rsx!{
        div { class: "mainmenu",
            h1 {"wsg twin"}
            
            "current ping is {current_ping}ms",br{}
            "median ping is {median_ping}ms",br{}
            if let Some(msg) = &*lastmessage.read() {
                "last message was: {msg}"
            } else {
                "no message received yet"
            }
            
            input {
                r#type: "text",
                value: "{text}",
                oninput: move |event| text.set(event.value()),
            }
            button {
                onclick: move |_| async move {let _ = socket.send(ClientMessage::Message(text.read().clone())).await;},
                "connect to websocket"
            }
        }
    }
}


#[get("/api/websocket_test")]
async fn websocket_test(options: WebSocketOptions) -> Result<Websocket<ClientMessage, ServerMessage, CborEncoding>> {
    Ok(options.on_upgrade(move |socket| async move {
        let (mut write, mut read) = socket.split();
        
        let mut pings: [u32;20] = unsafe {mem::transmute([const {MaybeUninit::<u32>::uninit()};20])};
        let mut pings_index = 0;
        let mut pings_recieved = 0;
        
        let mut median_ping = 0;

        let mut ping_instant = Instant::now();
        let mut ping_timer = tokio::time::sleep(Duration::from_secs(1));
        tokio::pin!(ping_timer);
        let mut ping_timer_enabled = true;
        
        loop {
            tokio::select!{
                Some(result) = read.next() => { match result {
                    Ok(msg) => match msg {
                            ClientMessage::Message(i) => _ = write.send(ServerMessage::Message(i.to_ascii_uppercase())).await,
                            ClientMessage::Ping => {
                                let ping = ping_instant.elapsed().as_millis() as u32;
                                tracing::info!("ping is {}",ping);

                                ping_timer.as_mut().reset(Instant::now()+Duration::from_secs(1));
                                ping_timer_enabled = true;
                                
                                pings[pings_index] = ping;
                                pings_index = (pings_index+1)%20;
                                if pings_recieved < 20 {pings_recieved += 1}
                        
                                let mut sorted = pings.clone();
                                sorted[0..pings_recieved].sort_unstable();
                                let mid = pings_recieved / 2;
                                median_ping = sorted[mid];
                        
                                _ = write.send(ServerMessage::PingInfo(ping, median_ping)).await;
                            }
                        },
                    Err(err) => { match err {
                        dioxus_fullstack::WebsocketError::ConnectionClosed { code, description } => {
                            tracing::info!("websocket connection closed");
                            break;
                        }
                        _ => ()
                    }}
                }}
                
                _ = &mut ping_timer, if ping_timer_enabled => {
                    ping_timer_enabled = false;
                    _ = write.send(ServerMessage::Ping).await;
                    ping_instant = Instant::now();
                    tracing::info!("sending ping");
                }
            }
        }
    }))
}