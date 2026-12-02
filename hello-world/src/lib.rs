use gromnie_scripting_api as gromnie;

struct HelloWorld {
    timer_id: Option<u64>,
}

impl gromnie::Script for HelloWorld {
    fn new() -> Self {
        HelloWorld { timer_id: None }
    }

    fn id(&self) -> &str {
        "hello-world"
    }

    fn name(&self) -> &str {
        "Hello World"
    }

    fn description(&self) -> &str {
        "Sends a greeting 5 seconds after an object is created"
    }

    fn on_load(&mut self) {
        gromnie::log("Hello World script loaded!");
    }

    fn on_unload(&mut self) {
        gromnie::log("Hello World script unloaded!");
    }

    fn subscribed_events(&self) -> Vec<u32> {
        // Listen to all events; we filter in on_event
        vec![gromnie::events::EVENT_ALL]
    }

    fn on_event(&mut self, event: gromnie::ScriptEvent) {
        use gromnie::host::*;

        match event {
            gromnie::ScriptEvent::Protocol(gromnie::ProtocolEvent::S2c(s2c_event)) => {
                match s2c_event {
                    S2cEvent::LoginCharacterSet(account) => {
                        gromnie::log(&format!("LoginCharacterSet received: {:?}", account));
                    }
                    S2cEvent::ItemCreateObject(_world_object) => {
                        // Only greet once per object creation burst
                        if self.timer_id.is_none() {
                            // Schedule a 5-second timer
                            self.timer_id = Some(gromnie::schedule_timer(5, "greeting"));
                            gromnie::log("Scheduled 5-second greeting timer");
                        }
                    }
                    S2cEvent::CharacterError(_error) => {
                        // Handle character error
                    }
                    _ => {}
                }
            }
            gromnie::ScriptEvent::Protocol(_) => {
                // Other protocol events (game events, parsed) need no handling here
            }
            gromnie::ScriptEvent::State(_state_event) => {
                // log
            }
            gromnie::ScriptEvent::System(_system_event) => {
                // log
            }
        }
    }

    fn on_tick(&mut self, _delta_millis: u64) {
        // Check if our timer has fired
        if let Some(timer_id) = self.timer_id {
            if gromnie::check_timer(timer_id) {
                gromnie::log("Timer fired! Sending greeting...");
                gromnie::send_chat("Hello from WASM! 👋");
                self.timer_id = None;
            }
        }
    }
}

gromnie::register_script!(HelloWorld);
