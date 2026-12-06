mod d_event;
mod d_main;
mod d_ticcmd;
mod doomdef;
mod doomstat;

mod dstrings;
mod sounds;

mod s_sound;
mod v_video;
mod w_wad;
mod z_zone;

mod f_finale;
mod f_wipe;

mod m_argv;
mod m_menu;
mod m_misc;

mod i_sound;
mod i_system;
mod i_video;

mod g_game;

mod am_map;
mod hu_stuff;
mod st_stuff;
mod wi_stuff;

mod p_setup;
// mod r_local;

use crate::d_main::doom_main;

fn main() {
    let _argv: Vec<String> = env::args().collect();

    doom_main();
}
