// const BGCOLOR: i32 = 7;
// const FGCOLOR: i32 = 8;

use crate::doomdef::{game_mission_t, game_mode_t, skill_t};
use crate::doomstat::{gamemission, gamemode, language, modifiedgame};

// use crate::dstrings;
// use crate::sounds;

use crate::d_event::{event_t, eventhead, events, eventtail};
use crate::d_ticcmd::ticcmd_t;

use crate::m_argv::M_CheckParm;
// use crate::s_sound;
// use crate::v_video;
use crate::w_wad::W_CheckNumForName;
// use crate::z_zone;

// use crate::f_finale;
// use crate::f_wipe;

// use crate::m_argv;
// use crate::m_menu;
// use crate::m_misc;

// use crate::i_sound;
// use crate::i_system;
// use crate::i_video;

// use crate::g_game;

// use crate::am_map;
// use crate::hu_stuff;
// use crate::st_stuff;
// use crate::wi_stuff;

// use crate::p_setup;

// fn doom_loop() {}

// const MAXWADFILES: i32 = 20;
// const wadfiles: Vec<String> = Vec::new();
// const devparm: bool = false;
// const nomonsters: bool = false;
// const respawnparm: bool = false;
// const fastparm: bool = false;
// const drone: bool = false;
// const singletics: bool = false;

// const inhelpscreens: bool = false;
// const startskill: skill_t = skill_t::sk_medium;
// const startepisode: i32 = 0;
// const startmap: i32 = 0;
// const autostart: bool = false;
// const debugfile: String = String::new();
// const advancedemo: bool = false;

// const wadfile: String = String::new();
// const mapdir: String = String::new();
// const basedefault: String = String::new();

// pub fn D_CheckNetGame() {}

// pub fn G_BuildTiccmd(cmd: ticcmd_t) {}

pub fn doom_main() {
    let p: i32 = 0;
    let file: String = String::new();

    // FindResponseFile();
    //
    // IdentifyVersion();

    let nomonsters = M_CheckParm("-nomonsters");
    let respawnparm = M_CheckParm("-respawn");
    let fastparm = M_CheckParm("-fast");
    let devparm = M_CheckParm("-devparm");
    let mut deathmatch: u8 = 0;
    if (M_CheckParm("-altdeath") > 0) {
        deathmatch = 2;
    }
    if M_CheckParm("-deathmatch") > 0 {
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
}
