use dioxus::prelude::*;

#[get("/api/game_websocket")]
pub async fn game_websocket(options: WebSocketOptions) -> Result<Websocket<String,String>> {
    OK(options.on_upgrade(move |socket| async move {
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