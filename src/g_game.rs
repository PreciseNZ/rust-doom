use doomdef;
use event_handler::{Event, evtype_t};

pub fn G_Responder(ev: Event) -> bool {
    if gamestate == 0 && ev::evtype == evtype_t::ev_keydown && ev::data1 == KEY_F12 {
        // Spy Mode
        return true;
    }
}
