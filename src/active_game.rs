use std::sync::Arc;

use dioxus::{fullstack::{WebSocketOptions, use_websocket}, prelude::*};

use crate::{networking::{self, Player, ServerStateResponse, Team}, websockets::{self, ClientMessage}};

struct GamePlayer {
    name: Arc<String>,
    team: Team,
    is_connected: bool,
}

// #[derive(Clone)]
pub struct GameState {
    red_name: String,
    blue_name: String,
    players: Vec<GamePlayer>,
}
impl GameState {
    fn new() -> Self {
        GameState {
            red_name: "Red".into(),
            blue_name: "Blue".into(),
            players: Vec::new(),
        }
    }
}

impl ServerStateResponse {
    pub fn into_gamestate(self) -> GameState {
        GameState {
            red_name: self.red_name,
            blue_name: self.blue_name,
            players: self.players.into_iter().map(|p| GamePlayer {
                name: Arc::new(p.name),
                team: p.team,
                is_connected: p.is_connected,
            }).collect(),
        }
    }
}

#[derive(Default)]
struct PlayerManageMenu {
    visible: bool,
    x: f64,
    y: f64,
    player: Arc<String>,
}

// #[derive(Props, Clone, PartialEq)]
// struct ActiveGameScreenProps{
//     game_state: GameState
// }

#[component]
pub fn ActiveGameScreen(room_name: Arc<String>) -> Element {
    
    let global_state = use_context::<crate::GlobalState>();
    let mut game_state = use_signal(|| GameState::new());

    let mut is_moderator = use_signal(||false);

    let mut socket = {let n = room_name.clone(); use_websocket(move || {
        let red_blue = if !global_state.red_name.is_empty() && !global_state.blue_name.is_empty() {
            Some((global_state.red_name.read().clone(), global_state.blue_name.read().clone()))
        } else {
            None
        };
        websockets::game_websocket((*n).clone(), global_state.player_name.read().clone(), red_blue, WebSocketOptions::new())
    })};
    use_future(move || async move {
        while let Ok(msg) = socket.recv().await {
            match msg {
                websockets::ServerMessage::Ping => {
                    _ = socket.send(ClientMessage::Ping).await;
                },
                websockets::ServerMessage::GameState(state) => {
                    tracing::info!("received a new gamestate");
                    let state: ServerStateResponse = ciborium::de::from_reader(state.as_slice()).unwrap();
                    let state = state.into_gamestate();
                    let me_player = state.players.iter()
                        .find(|p|*p.name==*global_state.player_name.read()).unwrap();
                    is_moderator.set(matches!(me_player.team,Team::Moderator));
                    game_state.set(state);
                }
                websockets::ServerMessage::Message(_) => todo!(),
                websockets::ServerMessage::RoomClosed => todo!(),
            }
        }
        tracing::error!("socket stopped bro");
    });
    

    let mut red_players = vec![];
    let mut blue_players = vec![];
    let mut moderators = vec![];
    let mut spectators = vec![];
    
    for p in &game_state.read().players {
        match p.team {
            Team::None => spectators.push(p.name.clone()),
            Team::Red => red_players.push(p.name.clone()),
            Team::Blue => blue_players.push(p.name.clone()),
            Team::Moderator => moderators.push(p.name.clone()),
        }
    }
    
    let mut player_manage_menu = use_signal(||PlayerManageMenu::default());
    rsx!{
        if player_manage_menu.read().visible {
            div {
                style: "position: fixed; inset: 0; z-index: 90",
                onclick: move |_| {
                    player_manage_menu.set(PlayerManageMenu::default());
                },
                div {
                    style: "position: fixed;
                        left:{player_manage_menu.read().x}px;
                        top:{player_manage_menu.read().y}px;
                        z-index:91;
                    ",
                    
                    button {
                        onclick: move |_| { let n = player_manage_menu.read().player.clone(); async move {
                            _ = socket.send(ClientMessage::Kick((*n).clone())).await;
                        }},
                        "Kick" }
                    button {
                        onclick: move |_| { let n = player_manage_menu.read().player.clone(); async move {
                            _ = socket.send(ClientMessage::MovePlayer((*n).clone(), Team::Red)).await;
                        }},
                        "Move to Red"
                    }
                    button {
                        onclick: move |_| { let n = player_manage_menu.read().player.clone(); async move {
                            _ = socket.send(ClientMessage::MovePlayer((*n).clone(), Team::Blue)).await;
                        }},
                        "Move to Blue"
                    }
                    button {
                        onclick: move |_| { let n = player_manage_menu.read().player.clone(); async move {
                            _ = socket.send(ClientMessage::MovePlayer((*n).clone(), Team::Moderator)).await;
                        }},
                        "Make Moderator"
                    }
                    button {
                        onclick: move |_| { let n = player_manage_menu.read().player.clone(); async move {
                            _ = socket.send(ClientMessage::MovePlayer((*n).clone(), Team::None)).await;
                        }},
                        "Make Spectator"
                    }
                }
            }
        }
        div { style: "
                display: flex;
                flex-direction: column;
                align-items: center;
                
            ",
            h1 { "{room_name}" }

            "spectators: ",br{} 
            for player in &spectators {
                PlayerPanel { name: player.clone(), menu: if is_moderator() {Some(player_manage_menu)} else {None} }
            }
            
            div { style: "
                    display:flex;
                    flex-direction:row;
                    justify-content: space-between;
                    width: 100vw;
                ",
                div { style: "
                    display:flex;flex-direction:column;padding: 5px 15px;
                    
                    border: 5px solid crimson;
                    border-left: none;
                    border-radius: 0px 10px 10px 0px;
                ",
                    h3 {"{game_state.read().red_name}'s players:"},
                    for player in &red_players {
                        PlayerPanel { name: player.clone(), menu: if is_moderator() {Some(player_manage_menu)} else {None} }
                    }
                }
                div { style: "width: 300px; display:flex; align-items:center; flex-direction:column;",
                    h3 {"moderators:"},
                    for player in &moderators {
                        PlayerPanel { name: player.clone(), menu: if is_moderator() {Some(player_manage_menu)} else {None} }
                    }
                }
                div { style: "
                    display:flex;flex-direction:column;padding: 5px 15px;
                    
                    border: 5px solid dodgerblue;
                    border-right: none;
                    border-radius: 10px 0px 0px 10px;
                ",
                    h3 {"{game_state.read().blue_name}'s players:"},
                    for player in &blue_players {
                        PlayerPanel { name: player.clone(), menu: if is_moderator() {Some(player_manage_menu)} else {None} }
                    }
                }
            }
        }
    }
}

#[component]
fn PlayerPanel(name: Arc<String>, menu: Option<Signal<PlayerManageMenu>>) -> Element {
    rsx!{button{
        onclick: move |event| if let Some(mut m) = menu {
            tracing::info!("clicked a player");
            m.set(PlayerManageMenu {
                visible: true,
                x: event.client_coordinates().x,
                y: event.client_coordinates().y,
                player: name.clone()
            })
        },
        "{name}"
    }}
}