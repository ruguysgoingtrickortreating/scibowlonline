use dioxus::prelude::*;
use components::alert_dialog::*;

const FAVICON: Asset = asset!("/assets/favicon.ico");
const MAIN_CSS: Asset = asset!("/assets/main.css");
const HEADER_SVG: Asset = asset!("/assets/header.svg");

#[cfg(feature="server")]
mod server;

mod networking;

mod active_game;
mod create_room_screen;
mod welcome_screen;
mod websocket_zone;

mod components;

fn main() {
    dioxus::logger::init(tracing::Level::INFO).expect("failed to init logger");
    dioxus::launch(App);
}

#[derive(Clone, Copy)]
struct GlobalState {
    player_name: Signal<String>,
}

enum CurrentScreen {
    Welcome,
    CreateRoom,
    ActiveGame(Signal<active_game::GameState>),
    EvilWebSocketZone,
}

#[component]
fn App() -> Element {
    {
        let player_name = use_signal(||String::new());
        use_context_provider(|| GlobalState {
            player_name
        });
    }

    let mut current_screen = use_signal(|| CurrentScreen::Welcome);
    let global_state = use_context::<GlobalState>();
    let mut popup_on = use_signal(|| false);
    let mut popup_text = use_signal(|| String::new());
    let mut loading = use_signal(||false);

    let join_room_chosen = move |room_id| async move {
        tracing::info!("clicked join room {room_id}");
        loading.set(true);
        let result = networking::join_room(global_state.player_name.read().clone(), room_id).await;
        loading.set(false);
        match result {
            Ok(val) => {
                current_screen.set(CurrentScreen::ActiveGame(use_signal(|| val.into_gamestate())))
            }
            Err(err) => {
                popup_text.set(format!("Error joining room: {err}"));
                popup_on.set(true);
            }
        }
    };
    let create_room_screen_pressed = move |_| {
        tracing::info!("clicked new room");
        current_screen.set(CurrentScreen::CreateRoom);
    };
    let websocket_screen_pressed = move |_| {
        tracing::info!("clicked websocket test screen");
        current_screen.set(CurrentScreen::EvilWebSocketZone);
    };

    let create_room_pressed = move |(room_name, red_name, blue_name)| async move {
        tracing::info!("pressed create room button");
        loading.set(true);
        let result = networking::create_room(global_state.player_name.read().clone(), room_name, red_name, blue_name).await;
        loading.set(false);
        match result {
            Ok(val) => {
                current_screen.set(CurrentScreen::ActiveGame(use_signal(||val.into_gamestate())));()
            }
            Err(err) => {
                popup_text.set(format!("Error creating room: {err}"));
                popup_on.set(true);
            }
        }
    };

    let current_screen = match &*current_screen.read() {
        CurrentScreen::Welcome => rsx!{
            welcome_screen::WelcomeScreen { join_room_chosen, create_room_pressed: create_room_screen_pressed, websocket_screen_pressed }
        },
        CurrentScreen::CreateRoom => rsx!{
            create_room_screen::CreateRoomScreen { create_room_pressed }
        },
        // CurrentScreen::Loading => rsx! {
        //     div { class: "loader" }
        // },
        CurrentScreen::ActiveGame(state) => rsx! {
            active_game::ActiveGameScreen { game_state: *state }
        },
        CurrentScreen::EvilWebSocketZone => websocket_zone::WebSocketZone(),
    };



    rsx! {
        document::Stylesheet { href: MAIN_CSS }
        document::Stylesheet { href: asset!("/assets/dx-components-theme.css") }
        {current_screen}
        if loading() {
            div { style: "position: absolute; top: 0; left: 0; width: 100%; height: 100%;
                background: rgba(0,0,0,0.5); z-index: 99;
                display: flex; align-items: center; justify-content: center;",
                div { class: "loader" }
            }
        }
        AlertDialog { open: popup_on(), on_open_change: move |v| popup_on.set(v),
            AlertDialogTitle { "Error" }
            AlertDialogDescription { "{popup_text()}" }
            AlertDialogActions {
                AlertDialogCancel {"Ok"}
            }
        }
    }
}

