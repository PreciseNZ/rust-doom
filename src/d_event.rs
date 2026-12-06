use std::sync::Mutex;

const MAXEVENTS: usize = 64;
static events: Mutex<[event_t; MAXEVENTS]> = Mutex::new([event_t::new(); MAXEVENTS]);
const eventhead: i32 = 0;
const eventtail: i32 = 0;
const gameaction: gameaction_t = gameaction_t::ga_nothing;

#[derive(Copy, Clone)]
pub enum evtype_t {
    ev_keydown,
    ev_keyup,
    ev_mouse,
    ev_joystick,
    none,
}

#[derive(Copy, Clone)]
pub struct event_t {
    evtype: evtype_t,
    data1: i32,
    data2: i32,
    data3: i32,
}

impl event_t {
    const fn new() -> event_t {
        event_t {
            evtype: evtype_t::none,
            data1: 0,
            data2: 0,
            data3: 0,
        }
    }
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

pub enum buttoncode_t {
    bt_attack,
    bt_use,
    bt_special,
    bt_specialmask,
    bt_change,
    bt_weaponmask,
    bt_weaponshift,
    bts_pause,
    bts_savegame,
    bts_savemask,
    bts_saveshift,
}
