use dioxus::prelude::*;

#[derive(Props, Clone, PartialEq)]
pub struct CreateRoomScreenProps {
    create_room_pressed: EventHandler<(String, String, String)>,
}

#[component]
pub fn CreateRoomScreen(props: CreateRoomScreenProps) -> Element {
    // let global_state = use_context::<crate::GlobalState>();
    
    let mut room_name = use_signal(|| String::new());
    let mut red_name = use_signal(|| String::new());
    let mut blue_name = use_signal(|| String::new());

    rsx! {
        div { class: "mainmenu",
            h1 { "create room" }
            div { class: "buttonrow",
                "room name:"
                input {
                    r#type: "text",
                    value: "{room_name}",
                    oninput: move |event| room_name.set(event.value()),
                }
            }
            div { class: "buttonrow",
                "red team name:"
                input {
                    r#type: "text",
                    value: "{red_name}",
                    oninput: move |event| red_name.set(event.value()),
                }
            }
            div { class: "buttonrow",
                "blue team name:"
                input {
                    r#type: "text",
                    value: "{blue_name}",
                    oninput: move |event| blue_name.set(event.value()),
                }
            }
            button {
                disabled: room_name.is_empty() || red_name.is_empty() || blue_name.is_empty(),
                onclick: move |_| async move {
                    props.create_room_pressed.call((
                        room_name.read().clone(),
                        red_name.read().clone(),
                        blue_name.read().clone()
                    ))
                },
                "create room"
            }
        }
    }
}