use gromnie_scripting_api as gromnie;

struct KeyboardLogger;

impl gromnie::Script for KeyboardLogger {
    fn new() -> Self {
        KeyboardLogger
    }

    fn id(&self) -> &str {
        "keyboard-logger"
    }

    fn name(&self) -> &str {
        "Keyboard Logger (WASM)"
    }

    fn description(&self) -> &str {
        "Logs all chat messages received (placeholder for keyboard input logging)"
    }

    fn on_load(&mut self) {
        gromnie::log("Keyboard Logger loaded!");
    }

    fn on_unload(&mut self) {
        gromnie::log("Keyboard Logger unloaded!");
    }

    fn subscribed_events(&self) -> Vec<u32> {
        vec![gromnie::events::EVENT_PROTOCOL_CHAT_MESSAGE]
    }

    fn on_event(&mut self, event: gromnie::ScriptEvent) {
        use gromnie::host::*;

        let line = match event {
            gromnie::ScriptEvent::Protocol(gromnie::ProtocolEvent::S2c(s2c_event)) => {
                match s2c_event {
                    S2cEvent::HearSpeech(msg) => Some(format!(
                        "Chat [type:0x{:02X}] {}: {}",
                        msg.message_type, msg.sender_name, msg.message
                    )),
                    S2cEvent::HearRangedSpeech(msg) => Some(format!(
                        "Chat [type:0x{:02X}] {}: {}",
                        msg.message_type, msg.sender_name, msg.message
                    )),
                    S2cEvent::TextboxChat(msg) => Some(format!(
                        "Chat [type:0x{:02X}]: {}",
                        msg.message_type, msg.message
                    )),
                    S2cEvent::TurbineChat(msg) => Some(format!(
                        "Chat [type:0x{:02X}] {}: {}",
                        msg.chat_type, msg.sender_name, msg.message
                    )),
                    _ => None,
                }
            }
            gromnie::ScriptEvent::Protocol(gromnie::ProtocolEvent::GameEvent(ordered)) => {
                match ordered.event {
                    GameEventMsg::HearDirectSpeech(msg) => Some(format!(
                        "Chat [type:0x{:02X}] {} tells you: {}",
                        msg.message_type, msg.sender_name, msg.message
                    )),
                    GameEventMsg::TransientString(msg) | GameEventMsg::PopUpString(msg) => {
                        Some(format!("Chat: {}", msg.message))
                    }
                    _ => None,
                }
            }
            _ => None,
        };

        if let Some(line) = line {
            gromnie::log(&line);
        }
    }

    fn on_tick(&mut self, _delta_millis: u64) {
        // No-op for event logger
    }
}

gromnie::register_script!(KeyboardLogger);
