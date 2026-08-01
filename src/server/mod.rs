use std::{collections::{BTreeMap, HashMap}, sync::LazyLock};

use dioxus::prelude::*;
use futures_util::lock::Mutex;
use serde::{Deserialize, Serialize};
use serde_repr::{Deserialize_repr, Serialize_repr};

use crate::networking::{Player, ServerStateResponse, Team};
use rapidhash::{HashMapExt, RapidHashMap};



#[derive(Default)]
pub struct ActiveGame {
    pub room_name: String,
    
    pub red_name: String,
    pub blue_name: String,

    pub players: BTreeMap<String, Player>,
}
impl ActiveGame {
    pub fn new(room_name: String, red_name: String, blue_name: String) -> ActiveGame {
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

pub static GAMES: LazyLock<Mutex<RapidHashMap<String, ActiveGame>>> = LazyLock::new(||Mutex::new(RapidHashMap::new()));