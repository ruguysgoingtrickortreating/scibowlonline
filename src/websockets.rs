use dioxus::{fullstack::{CborEncoding, WebSocketOptions, Websocket}, prelude::*};
use serde::{Deserialize, Serialize};
use std::{sync::Arc, time::Duration};
use futures_util::{SinkExt, StreamExt};
use tokio::{sync::broadcast::Receiver, time::Instant};

use crate::{networking::Team, server};


#[derive(Serialize,Deserialize)]
pub enum ClientMessage {
    Ping,
    Buzz,
    Kick(String),
    MovePlayer(String, Team),
}
// #[derive(Serialize,Deserialize)]
// pub enum AdminAction {
//     Kick(String),
//     MakeRed(String),
//     MakeBlue(String),
//     MakeSpectator(String),
//     MakeModerator(String)
// }

#[derive(Serialize,Deserialize)]
pub enum ServerMessage {
    Ping,
    GameState(Vec<u8>),
    Message(String),
    RoomClosed,
}

#[get("/api/game_websocket?room_name&player_name&red_blue_name")]
pub async fn game_websocket(room_name: String, player_name:String, red_blue_name:Option<(String,String)>, options: WebSocketOptions) -> Result<Websocket<ClientMessage,ServerMessage,CborEncoding>> {
    use crate::server::{self, WebsocketEvent};
    
    tracing::info!("CREATING WEBSOCKET {player_name}");
    
    let is_creating = red_blue_name.is_some();
    if let Some((red_name, blue_name)) = red_blue_name {
        server::create_game_thread(room_name.clone(), player_name.clone(), red_name, blue_name);
    }

    Ok(options.on_upgrade(move |socket| async move {
        
        tracing::info!("created socket for {player_name}");

        let (mut write, mut read) = socket.split();
        
        let mut pings: [u32;20] = unsafe {std::mem::transmute([const {std::mem::MaybeUninit::<u32>::uninit()};20])};
        let mut pings_index = 0;
        let mut pings_recieved = 0;
        
        let mut median_ping = 0;

        let mut ping_instant = Instant::now();
        let mut ping_timer = tokio::time::sleep(Duration::from_secs(1));
        tokio::pin!(ping_timer);
        let mut ping_timer_enabled = true;

        let Some(lock) = server::GAME_INPUTS.get(&room_name) else {
            eprintln!("did not find room");
            return
        };
        let lock = lock.lock().await;
        let mut server_message_listener = {
            let Some(l) = &lock.1 else {println!("evil");return};
            l.subscribe()
        };
        let Some(server_input) = lock.0.clone() else {println!("evil");return};
        drop(lock);
        let player_name = Arc::new(player_name);
        
        if !is_creating {
            server_input.send((player_name.clone(),WebsocketEvent::Connected)).await;
        } else {
            server_input.send((player_name.clone(),WebsocketEvent::CreatorConnected)).await;
        }
        
        loop {
            tokio::select!{
                Some(result) = read.next() => { match result {
                    Ok(msg) => match msg {
                            ClientMessage::Ping => {
                                let ping = ping_instant.elapsed().as_millis() as u32;
                                // tracing::info!("ping is {}",ping);

                                ping_timer.as_mut().reset(Instant::now()+Duration::from_secs(1));
                                ping_timer_enabled = true;
                                
                                pings[pings_index] = ping;
                                pings_index = (pings_index+1)%20;
                                if pings_recieved < 20 {pings_recieved += 1}
                        
                                let mut sorted = pings.clone();
                                sorted[0..pings_recieved].sort_unstable();
                                let mid = pings_recieved / 2;
                                median_ping = sorted[mid];
                        
                                // _ = write.send_all(ServerMessage::PingInfo(ping, median_ping)).await;
                            }
                            ClientMessage::Buzz => {}
                            ClientMessage::Kick(player) => {}
                            ClientMessage::MovePlayer(player, team) => {
                                server_input.send((player_name.clone(),WebsocketEvent::MovePlayer(player, team))).await;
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

                msg = server_message_listener.recv() => {
                    tracing::info!("got a new state");
                    match msg {
                        Ok(val) => {
                            _ = write.send(ServerMessage::GameState(val)).await;
                        }
                        Err(_) => {
                            _ = write.send(ServerMessage::RoomClosed).await;
                            return;
                        }
                    }
                }
                
                _ = &mut ping_timer, if ping_timer_enabled => {
                    ping_timer_enabled = false;
                    _ = write.send(ServerMessage::Ping).await;
                    ping_instant = Instant::now();
                    // tracing::info!("sending ping");
                }
            }
        }
    }))
}