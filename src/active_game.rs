use dioxus::prelude::*;

use crate::networking::{self, Player, ServerStateResponse, Team};

#[derive(Clone)]
pub struct GameState {
    room_name: String,
    red_name: String,
    blue_name: String,
    players: Vec<networking::Player>,
}
// impl PartialEq for GameState {
//     fn eq(&self, other: &Self) -> bool {
//         // self.room_name == other.room_name ||
//         // self.red_name == other.red_name ||
//         // self.blue_name == other.blue_name ||
//         // self.players.len() == other.players.len()
//         true
//     }
// }


impl ServerStateResponse {
    pub fn into_gamestate(self) -> GameState {
        GameState {
            room_name: self.room_name,
            red_name: self.red_name,
            blue_name: self.blue_name,
            players: self.players,
        }
    }
}

// #[derive(Props, Clone, PartialEq)]
// struct ActiveGameScreenProps{
//     game_state: GameState
// }

#[component]
pub fn ActiveGameScreen(game_state: Signal<GameState>) -> Element {
    
    let game_state = game_state.read();
    let mut red_players = vec![];
    let mut blue_players = vec![];
    let mut moderators = vec![];
    let mut spectators = vec![];
    
    for player in &game_state.players {
        match player.team {
            Team::None => spectators.push(player),
            Team::Red => red_players.push(player),
            Team::Blue => blue_players.push(player),
            Team::Moderator => moderators.push(player),
        }
    }    

    rsx!{
        div { style: "
                display: flex;
                flex-direction: column;
                align-items: center;
                
            ",
            h1 { "{game_state.room_name}" }

            "spectators: ",br{} 
            for player in spectators.iter() {
                "{player.name}",br{}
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
                    h3 {"{game_state.red_name}'s players:"},
                    for player in red_players {
                        "{player.name}",br{}
                    }
                }
                div { style: "width: 300px; display:flex; align-items:center; flex-direction:column;",
                    h3 {"moderators:"},
                    for player in moderators {
                        "{player.name}",br{}
                    }
                }
                div { style: "
                    display:flex;flex-direction:column;padding: 5px 15px;
                    
                    border: 5px solid dodgerblue;
                    border-right: none;
                    border-radius: 10px 0px 0px 10px;
                ",
                    h3 {"{game_state.blue_name}'s players:"},
                    for player in blue_players {
                        "{player.name}",br{}
                    }
                }
            }
        }
    }
}