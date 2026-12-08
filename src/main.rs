mod doomdef;
mod doomstat;
mod event_handler;
mod m_argv;
mod wad_store;

use crate::doomdef::{game_mission_t, game_mode_t, skill_t};
use crate::doomstat::{gamemission, language, modifiedgame};
use crate::event_handler::{Event, Events};
use crate::m_argv::check_param;
use crate::wad_store::{WadHeader, WadStore};

fn main() -> std::io::Result<()> {
    let p: i32 = 0;
    let file: String = String::new();

    // Load game mode and WAD file.
    let gamemode = game_mode_t::registered;
    let wadfile = WadStore::load("doom.wad")?;
    if let Some(header) = wadfile.header() {
        println!("{ :?}", header);
    }

    let events = Events::new();
    let nomonsters = check_param("-nomonsters");
    let respawnparm = check_param("-respawn");
    let fastparm = check_param("-fast");
    let devparm = check_param("-devparm");
    let mut deathmatch: u8 = 0;
    if (check_param("-altdeath") > 0) {
        deathmatch = 2;
    }
    if check_param("-deathmatch") > 0 {
        deathmatch = 1;
    }
    match gamemode {
        game_mode_t::retail => {
            println!("The Ultimate DOOM Startup");
        }
        game_mode_t::shareware => {
            println!("DOOM Shareware Startup");
        }
        game_mode_t::registered => {
            println!("DOOM Registered Startup");
        }
        game_mode_t::commercial => {
            println!("DOOM 2: Hell on Earth");
        }
        _ => {
            println!("Public DOOM");
        }
    }
    Ok(())
}

fn D_ProcessEvents() {}
