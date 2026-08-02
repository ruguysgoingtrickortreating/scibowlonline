use dioxus::{fullstack::AsStatusCode, prelude::*};
use serde::{Deserialize, Serialize};
use serde_repr::{Deserialize_repr, Serialize_repr};

use crate::server;

#[derive(Serialize, Deserialize)]
pub struct ServerStateResponse {
    pub room_name: String,
    pub red_name: String,
    pub blue_name: String,
    pub players: Vec<Player>,
}

#[derive(Serialize, Deserialize, Clone)]
pub struct Player {
    pub name: String,
    pub team: Team,
    pub is_connected: bool,
}

#[derive(Serialize_repr, Deserialize_repr, Copy, Clone, PartialEq, Eq)]
#[repr(u8)]
pub enum Team {
    None,
    Red,
    Blue,
    Moderator
}

#[derive(Serialize, Deserialize, Clone)]
pub enum CreateRoomError {
    RoomNameAlreadyExists,
    ServerError(ServerFnError)
}
impl AsStatusCode for CreateRoomError {
    fn as_status_code(&self) -> StatusCode {
        match self {
            Self::RoomNameAlreadyExists => StatusCode::CONFLICT,
            Self::ServerError(_) => StatusCode::INTERNAL_SERVER_ERROR,
        }
    }
}
impl From<ServerFnError> for CreateRoomError {
    fn from(value: ServerFnError) -> Self {
        Self::ServerError(value)
    }
}
impl std::fmt::Display for CreateRoomError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", match self {
            Self::RoomNameAlreadyExists => "Room name already exists".into(),
            Self::ServerError(s) => format!("Encountered a server error: {s}")
        })
    }
}

#[derive(Serialize, Deserialize)]
pub enum JoinRoomError {
    RoomNameDoesNotExist,
    PlayerNameAlreadyExists,
    ServerError(ServerFnError)
}
impl AsStatusCode for JoinRoomError {
    fn as_status_code(&self) -> StatusCode {
        match self {
            Self::RoomNameDoesNotExist => StatusCode::NOT_FOUND,
            Self::PlayerNameAlreadyExists => StatusCode::CONFLICT,
            Self::ServerError(_) => StatusCode::INTERNAL_SERVER_ERROR
        }
    }
}
impl From<ServerFnError> for JoinRoomError {
    fn from(value: ServerFnError) -> Self {
        Self::ServerError(value)
    }
}
impl std::fmt::Display for JoinRoomError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", match self {
            Self::PlayerNameAlreadyExists => "Player name already exists".into(),
            Self::RoomNameDoesNotExist => "Room with that name does not exist".into(),
            Self::ServerError(s) => format!("Encountered a server error: {s}")
        })
    }
}

// #[post("/api/create_room")]
// pub async fn create_room(player_name: String, room_name: String, red_name: String, blue_name: String) -> Result<ServerStateResponse, CreateRoomError>{
//     use tokio::sync::Mutex;

//     if server::GAMES.contains_key(&room_name) {
//         return Err(CreateRoomError::RoomNameAlreadyExists)
//     }
    
//     let mut new_room = server::ActiveGame::new(room_name.clone(), red_name, blue_name);

//     new_room.add_player(player_name, Team::Moderator);
//     let response = new_room.create_network_response();
//     server::GAMES.insert(room_name, Mutex::new(new_room));
    
//     Ok(response)
// }

// #[post("/api/join_room")]
// pub async fn join_room(player_name: String, room_name: String) -> Result<ServerStateResponse, JoinRoomError> {
//     let Some(room) = server::GAMES.get_mut(&room_name) else {
//         return Err(JoinRoomError::RoomNameDoesNotExist)
//     };
//     let mut room = room.lock().await;
    
//     if room.add_player(player_name, Team::None) == false {
//         return Err(JoinRoomError::PlayerNameAlreadyExists)
//     }
    
//     Ok(room.create_network_response())
// }