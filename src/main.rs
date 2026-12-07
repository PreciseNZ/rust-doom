mod d_event;
mod d_ticcmd;
mod doomdef;
mod doomstat;
mod m_argv;
mod wad_store;

use std::fs;
use std::io;
use std::path::Path;

use crate::doomdef::{game_mission_t, game_mode_t, skill_t};
use crate::doomstat::{gamemission, language, modifiedgame};
use crate::m_argv::check_param;
use crate::wad_store::WadStore;

fn main() -> std::io::Result<()> {
    let p: i32 = 0;
    let file: String = String::new();

    // Load game mode and WAD file.
    let gamemode = game_mode_t::registered;
    let wadfile = WadStore::load("doom.wad")?;
    let header_id: Option<[u8; 4]> =
        wadfile.with_bytes(|b| b.get(0..4).and_then(|slice| slice.try_into().ok()));
    println!("WAD header: {:?}", header_id);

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
