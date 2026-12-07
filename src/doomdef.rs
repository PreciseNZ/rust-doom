// const BASE_WIDTH: i32 = 320;
// const SCREEN_MUL: i32 = 1;
// const INV_ASPECT_RATIO: f32 = 0.625;
// const SCREENWIDTH: i32 = 320;
// const SCREENHEIGHT: i32 = 200;
// const MAXPLAYERS: i32 = 4;
// const TICRATE: i32 = 35;
//
#[derive(PartialEq)]
pub enum game_mode_t {
    shareware,
    registered,
    commercial,
    retail,
    indetermined,
}

pub enum game_mission_t {
    doom,
    doom2,
    pack_tnt,
    pack_plut,
    none,
}

pub enum language_t {
    english,
    french,
    german,
    unknonwn,
}

pub enum skill_t {
    sk_baby,
    sk_easy,
    sk_medium,
    sk_hard,
    sk_nightmare,
}

// pub enum card_t {
//     it_bluecard,
//     it_yellowcard,
//     it_redcard,
//     it_blueskull,
//     it_yellowskull,
//     it_redskull,
//
//     NUMCARDS,
// }
//
// pub enum weapontype_t {
//     wp_fist,
//     wp_pistol,
//     wp_shotgun,
//     wp_chaingun,
//     wp_missile,
//     wp_plasma,
//     wp_bfg,
//     wp_chainsaw,
//     wp_supershotgun,
//
//     NUMWEAPONS,
//
//     // No pending weapon change.
//     wp_nochange,
// }
//
// pub enum ammotype_t {
//     am_clip,  // Pistol / chaingun ammo.
//     am_shell, // Shotgun / double barreled shotgun.
//     am_cell,  // Plasma rifle, BFG.
//     am_misl,  // Missile launcher.
//     NUMAMMO,
//     am_noammo, // Unlimited for chainsaw / fist.
// }
//
// pub enum powertype_t {
//     pw_invulnerability,
//     pw_strength,
//     pw_invisibility,
//     pw_ironfeet,
//     pw_allmap,
//     pw_infrared,
//     NUMPOWERS,
// }
//
// pub struct Powerduration {
//     INVULNTICS: i32,
//     INVISTICS: i32,
//     INFRATICS: i32,
//     IRONTICS: i32,
// }
//
// impl Powerduration {
//     pub fn new() -> Powerduration {
//         Powerduration {
//             INVULNTICS: (30 * TICRATE),
//             INVISTICS: (60 * TICRATE),
//             INFRATICS: (120 * TICRATE),
//             IRONTICS: (60 * TICRATE),
//         }
//     }
// }
