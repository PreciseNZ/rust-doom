use crate::{doomdef::game_mode_t, doomstat::gamemode};

pub struct Events {
    eventhead: u32,
    eventtail: u32,
    events: Vec<Event>,
}

impl Events {
    pub fn new() -> Self {
        Self {
            eventhead: 0,
            eventtail: 0,
            events: Vec::new(),
        }
    }

    pub fn process(&self) {
        while self.eventhead != self.eventtail {}
    }
}

#[derive(Copy, Clone)]
pub struct Event {
    evtype: evtype_t,
    data1: i32,
    data2: i32,
    data3: i32,
}

impl Event {
    const fn new() -> Event {
        Event {
            evtype: evtype_t::none,
            data1: 0,
            data2: 0,
            data3: 0,
        }
    }
}

#[derive(Copy, Clone)]
pub enum evtype_t {
    ev_keydown,
    ev_keyup,
    ev_mouse,
    ev_joystick,
    none,
}

pub enum gameaction_t {
    ga_nothing,
    ga_loadlevel,
    ga_newgame,
    ga_loadgame,
    ga_savegame,
    ga_playdemo,
    ga_completed,
    ga_victory,
    ga_worlddone,
    ga_screenshot,
}
