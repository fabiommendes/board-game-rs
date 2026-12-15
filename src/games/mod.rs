#[cfg(feature = "game_arimaa")]
pub mod arimaa;
#[cfg(feature = "game_ataxx")]
pub mod ataxx;
#[cfg(feature = "game_chess")]
pub mod chess;
#[cfg(feature = "game_connect4")]
pub mod connect4;
#[cfg(feature = "game_go")]
pub mod go;
#[cfg(feature = "game_hnefatafl")]
pub mod hnefatafl;
#[cfg(feature = "game_onitama")]
pub mod onitama;
#[cfg(feature = "game_oware")]
pub mod oware;
#[cfg(feature = "game_sttt")]
pub mod sttt;
#[cfg(feature = "game_ttt")]
pub mod ttt;

#[cfg(all(
    feature = "game_connect4",
    feature = "game_hnefatafl",
    feature = "game_onitama",
    feature = "game_ttt"
))]
pub mod anygame;

pub mod dummy;
pub mod max_length;
