use std::{collections::{BTreeMap, HashMap}, sync::{LazyLock, mpsc}};

use dashmap::DashMap;
use dioxus::prelude::*;
use futures_util::lock::Mutex;
use serde::{Deserialize, Serialize};
use serde_repr::{Deserialize_repr, Serialize_repr};
use tokio::sync::broadcast;

use crate::networking::{Player, ServerStateResponse, Team};
use rapidhash::{HashMapExt, RapidHashMap};


pub enum WebsocketEvent {
    Connected,
    Buzz,
    Disconnected
}

#[derive(Default)]
pub struct ActiveGame {
    pub room_name: String,
    
    pub red_name: String,
    pub blue_name: String,

    pub players: BTreeMap<String, Player>,

    pub websocket_input: mpsc::Sender<(String,WebsocketEvent)>,
    pub broadcast: broadcast::Receiver<String>,
}
impl ActiveGame {
    pub fn new(room_name: String, red_name: String, blue_name: String) -> ActiveGame {
        let ()
        ActiveGame {
            room_name, red_name, blue_name, ..Default::default()
        }
    }
    pub fn add_player(&mut self, name: String, team: Team) -> bool {
        if self.players.contains_key(&name) {return false}
        self.players.insert(name.clone(), Player {name, team});
        return true;
    }
    pub fn create_network_response(&self) -> ServerStateResponse {
        ServerStateResponse {
            room_name: self.room_name.clone(),
            red_name: self.red_name.clone(),
            blue_name: self.blue_name.clone(),
            players: self.players.values().cloned().collect(),
        }
    }
}

pub static GAMES: LazyLock<DashMap<String, Mutex<ActiveGame>>> = LazyLock::new(||DashMap::new());

fn create_game_thread() -> (mspc::Sender<(String, WebsocketInputEvent)>,broadcast::Receiver<String>) {
    let (sender, reciever) = mpsc::channel();
    let (broadcaster, listener) = broadcast::channel(16);
    tokio::spawn(async move {
        while let Ok((playername, msg)) = reciever.recv() { match msg {
            WebsocketEvent::Connected => 
        }}
    });
    (sender, listener)
}