pub struct ticcmd_t {
    forwardmove: char, // *2048 for move
    sidemove: char,    // *2048 for move
    angleturn: u16,    // <<16 for angle delta
    consistancy: u16,  // checks for net game
    chatchar: char,
    buttons: char,
}
