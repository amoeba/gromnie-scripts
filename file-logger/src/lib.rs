use gromnie_scripting_api as gromnie;
use std::fs::OpenOptions;
use std::io::Write;

struct FileLoggerScript {
    log_file: Option<std::fs::File>,
}

impl gromnie::Script for FileLoggerScript {
    fn new() -> Self {
        FileLoggerScript { log_file: None }
    }

    fn id(&self) -> &str {
        "file-logger"
    }

    fn name(&self) -> &str {
        "File Logger"
    }

    fn description(&self) -> &str {
        "Logs chat messages to /script_data/chat.log"
    }

    fn on_load(&mut self) {
        // Open log file in append mode
        // WASI preopens /script_data to ~/.config/gromnie/script_data/
        match OpenOptions::new()
            .create(true)
            .append(true)
            .open("/script_data/chat.log")
        {
            Ok(file) => {
                self.log_file = Some(file);

                // Write a startup message
                if let Some(ref mut f) = self.log_file {
                    let _ = writeln!(f, "\n=== File Logger WASM started ===");
                    let _ = f.flush();
                }

                gromnie::log("File logger started - logging to /script_data/chat.log");
            }
            Err(e) => {
                // Can't log to file
                let error_msg = format!("Failed to open log file: {}", e);
                gromnie::log(&error_msg);
                gromnie::send_chat(&error_msg);
            }
        }
    }

    fn on_unload(&mut self) {
        // Write shutdown message and close file
        if let Some(ref mut f) = self.log_file {
            let _ = writeln!(f, "=== File Logger WASM stopped ===\n");
            let _ = f.flush();
        }
        self.log_file = None;
        gromnie::log("File logger stopped");
    }

    fn subscribed_events(&self) -> Vec<u32> {
        // Subscribe to chat messages
        vec![gromnie::events::EVENT_PROTOCOL_CHAT_MESSAGE]
    }

    fn on_event(&mut self, event: gromnie::ScriptEvent) {
        use gromnie::host::*;

        let (text, message_type) = match event {
            gromnie::ScriptEvent::Protocol(gromnie::ProtocolEvent::S2c(s2c_event)) => {
                match s2c_event {
                    S2cEvent::HearSpeech(msg) => (
                        format!("{} says, \"{}\"", msg.sender_name, msg.message),
                        msg.message_type,
                    ),
                    S2cEvent::HearRangedSpeech(msg) => (
                        format!("{} says, \"{}\"", msg.sender_name, msg.message),
                        msg.message_type,
                    ),
                    S2cEvent::TextboxChat(msg) => (msg.message, msg.message_type),
                    S2cEvent::TurbineChat(msg) => (
                        format!("{} says, \"{}\"", msg.sender_name, msg.message),
                        msg.chat_type,
                    ),
                    _ => return,
                }
            }
            gromnie::ScriptEvent::Protocol(gromnie::ProtocolEvent::GameEvent(ordered)) => {
                match ordered.event {
                    GameEventMsg::HearDirectSpeech(msg) => (
                        format!("{} tells you, \"{}\"", msg.sender_name, msg.message),
                        msg.message_type,
                    ),
                    GameEventMsg::TransientString(msg) => (msg.message, 0),
                    GameEventMsg::PopUpString(msg) => (msg.message, 0),
                    _ => return,
                }
            }
            _ => return,
        };

        if let Some(ref mut file) = self.log_file {
            // Get current timestamp
            let timestamp = gromnie::get_event_time_millis();

            // Log the chat message
            let log_entry = format!("[{}] [type:0x{:02X}] {}\n", timestamp, message_type, text);

            if let Err(e) = file.write_all(log_entry.as_bytes()) {
                // If write fails, log the error
                let error_msg = format!("Log write failed: {}", e);
                gromnie::log(&error_msg);
                gromnie::send_chat(&error_msg);
            } else {
                // Flush to ensure it's written immediately
                let _ = file.flush();
            }
        }
    }

    fn on_tick(&mut self, _delta_millis: u64) {
        // No periodic logic needed
    }
}

gromnie::register_script!(FileLoggerScript);
