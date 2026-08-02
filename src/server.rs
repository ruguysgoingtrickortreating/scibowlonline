use std::{collections::{BTreeMap, HashMap}, sync::{Arc, LazyLock}};

use dashmap::DashMap;
use dioxus::prelude::*;
use serde::{Deserialize, Serialize};
use serde_repr::{Deserialize_repr, Serialize_repr};
use tokio::sync::{Mutex, broadcast, mpsc};

use crate::networking::{Player, ServerStateResponse, Team};
use rapidhash::{HashMapExt, RapidHashMap};


pub enum WebsocketEvent {
    Connected,
    CreatorConnected,
    Buzz,
    MovePlayer(String, Team),
    KickPlayer(String),
    Disconnected
}


// pub struct ActiveGame {
//     pub mpsc_input: mpsc::Sender<(Arc<String>,WebsocketEvent)>,
//     pub broadcast_listener: broadcast::Receiver<Vec<u8>>,
// }
// impl ActiveGame {
//     pub fn new(room_name: String, red_name: String, blue_name: String) -> ActiveGame {
//         let (sender, listener) = create_game_thread(room_name.clone());
//         ActiveGame {
//             room_name,
//             red_name,
//             blue_name,
//             players: BTreeMap::new(),
//             mpsc_input: sender,
//             broadcast_listener: listener,
//         }
//     }
//     pub fn add_player(&mut self, name: String, team: Team) -> bool {
//         if self.players.contains_key(&name) {return false}
//         self.players.insert(name.clone(), Player {name, team, is_connected: true});
//         return true;
//     }
// }

pub static GAME_INPUTS: LazyLock<DashMap<String, Mutex<(
    Option<mpsc::Sender<(Arc<String>,WebsocketEvent)>>,
    // Option<mpsc::Sender<()>>,
    Option<broadcast::Sender<Vec<u8>>>
)>>> = LazyLock::new(||DashMap::new());

#[derive(Default)]
struct Game {
    room_name: String,
    
    red_name: String,
    blue_name: String,

    players: BTreeMap<String, Player>,
}
impl Game {
    pub fn create_network_response(&self) -> ServerStateResponse {
        ServerStateResponse {
            room_name: self.room_name.clone(),
            red_name: self.red_name.clone(),
            blue_name: self.blue_name.clone(),
            players: self.players.values().cloned().collect(),
        }
    }
}
pub fn create_game_thread(room_name: String, initial_player_name: String, red_name: String, blue_name: String) {
    let (sender, mut receiver) = mpsc::channel::<(Arc<String>,WebsocketEvent)>(16);
    let (broadcaster, listener) = broadcast::channel(16);
    let player = Player {
        name: initial_player_name.clone(),
        team: Team::Moderator,
        is_connected: true,
    };
    let mut map = BTreeMap::new();
    map.insert(initial_player_name,player);
    let mut game = Game {
        room_name: room_name.clone(),
        red_name,
        blue_name,
        players: map,
        ..Default::default()
    };
    
    GAME_INPUTS.insert(room_name.clone(), Mutex::new((Some(sender.clone()),Some(broadcaster.clone()))));
    // GAME_INPUTS.insert("diddy".into(),Arc::new(Mutex::new((sender,broadcaster.clone()))));
    tracing::info!("created room {room_name}");

    tokio::spawn(async move {
        fn send_update(game: &Game, broadcaster: &broadcast::Sender<Vec<u8>>) {
            let mut bytes = Vec::<u8>::new();
            let _ = ciborium::ser::into_writer(&game.create_network_response(), &mut bytes);
            if let Err(e) = broadcaster.send(bytes) {tracing::error!("error broadcasting: {e}")};
        }
        while let Some((requester, msg)) = receiver.recv().await {
            tracing::info!("received a websocket event");
            match msg {
            WebsocketEvent::Connected => {
                tracing::info!("someone connected holy crap");
                let player = Player {
                    name: (*requester).clone(),
                    team: Team::None,
                    is_connected: true,
                };
                game.players.insert((*requester).clone(), player);
                send_update(&game,&broadcaster)
            }
            WebsocketEvent::CreatorConnected => {send_update(&game,&broadcaster)}
            WebsocketEvent::Buzz => {todo!()}
            WebsocketEvent::MovePlayer(player_name, team) => {
                if game.players.get(&*requester).unwrap().team != Team::Moderator {
                    tracing::error!("Non-moderator `{requester}` attempted move!");
                    return;
                }
                let Some(player) = game.players.get_mut(&player_name) else {
                    tracing::error!("Attempted to move invalid player `{player_name}`");
                    return;
                };
                tracing::info!("moved player `{player_name}`");
                player.team = team;
                send_update(&game,&broadcaster)
            }
            WebsocketEvent::KickPlayer(player) => {}
            WebsocketEvent::Disconnected => {
                let Some(player) = game.players.get_mut(&*requester) else {
                    tracing::error!("Attempted to disconnect nonexistent player `{requester}` in game `{room_name}`!");
                    continue;
                };
                player.is_connected = false;

                send_update(&game,&broadcaster)
            }
        }}
    });
    tracing::info!("epically returning");
}