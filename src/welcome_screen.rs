use dioxus::prelude::*;

#[derive(Props, Clone, PartialEq)]
pub struct WelcomeScreenProps {
    join_room_chosen: EventHandler<String>,
    create_room_pressed: EventHandler<()>,
    websocket_screen_pressed: EventHandler<()>,
}

#[component]
pub fn WelcomeScreen(props: WelcomeScreenProps) -> Element {
    let mut join_room_name = use_signal(|| String::new());
    let mut global_state = use_context::<crate::GlobalState>();

    rsx! {
        div { class: "mainmenu",
            h1 { "scibowl 🥣" }
            "welcome to scibowl"
            div { class: "buttonrow",
                "enter name:"
                input {
                    r#type: "text",
                    value: "{global_state.player_name}",
                    oninput: move |event| global_state.player_name.set(event.value()),
                }
            }
            
            div { style: "display:flex;flex-direction:row;gap:30px;padding:30px 0px",
                div { class: "buttonrow",
                    "join room:"
                    input {
                        r#type: "text",
                        value: "{join_room_name}",
                        oninput: move |event| join_room_name.set(event.value()),
                        onkeydown: move |event: KeyboardEvent| {
                            if event.key() == Key::Enter {
                                props.join_room_chosen.call(join_room_name.read().clone())
                            }
                        },
                    }
                    button { onclick: move |_| props.join_room_chosen.call(join_room_name.read().clone()),
                        disabled: global_state.player_name.is_empty() || join_room_name.is_empty(),
                        "ok"
                    }
                }
                "or",
                button {
                    style: "width: 300px; height: 25px",
                    onclick: move |_| {props.create_room_pressed.call(())},
                    disabled: global_state.player_name.is_empty(),
                    "create new room"
                }
            }
            button {
                style: "width: 300px; height: 25px",
                onclick: move |_| {props.websocket_screen_pressed.call(())},
                "evil websocket zone"
            }
        }
    }
}
