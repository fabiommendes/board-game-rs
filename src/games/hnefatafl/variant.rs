use crate::{board::Player, util::square_grid::SquareGrid};

use super::{CellInfo, Piece, Rules, TaflBoard};

const CLASSIC_11: &str = "\
x  *****  x\n\
     *     \n\
           \n\
*    o    *\n\
*   ooo   *\n\
** ooKoo **\n\
*   ooo   *\n\
*    o    *\n\
           \n\
     *     \n\
x  *****  x";

const BRANDUBH_7: &str = "\
x  *  x\n\
   *   \n\
   o   \n\
**oKo**\n\
   o   \n\
   *   \n\
x  *  x";

// Saami
const TABLUT_9: &str = "\
x  ***  x\n\
    *    \n\
    o    \n\
*   o   *\n\
**ooKoo**\n\
*   o   *\n\
    o    \n\
    *    \n\
x  ***  x";

const LINE_11: &str = "\
x  *****  x\n\
     *     \n\
     o     \n\
*    o    *\n\
*    o    *\n\
**oooKooo**\n\
*    o    *\n\
*    o    *\n\
     o     \n\
     *     \n\
x  *****  x";

const TAWLBWRDD_11: &str = "\
x   ***   x\n\
    * *    \n\
     *     \n\
     o     \n\
**  ooo  **\n\
* *ooKoo* *\n\
**  ooo  **\n\
     o     \n\
     *     \n\
    * *    \n\
x   ***   x";

const LEWISS_11: &str = "\
x   ***   x\n\
    ***    \n\
     o     \n\
     o     \n\
**   o   **\n\
**oooKooo**\n\
**   o   **\n\
     o     \n\
     o     \n\
    ***    \n\
x   ***   x";

const PARLETT_13: &str = "\
x   *****   x\n\
     * *     \n\
      *      \n\
      o      \n\
*   o   o   *\n\
**   ooo   **\n\
* *o oKo o* *\n\
**   ooo   **\n\
*   o   o   *\n\
      o      \n\
      *      \n\
     * *     \n\
x   *****   x";

const DAMIEN_WALKER_15: &str = "\
x    *****    x\n\
      ***      \n\
       *       \n\
       *       \n\
       o       \n\
*     ooo     *\n\
**   o o o   **\n\
****oooKooo****\n\
**   o o o   **\n\
*     ooo     *\n\
       o       \n\
       *       \n\
       *       \n\
      ***      \n\
x    *****    x";

const ALEA_EVANGELII_19: &str = "\
x *  *       *  * x\n\
                   \n\
*    *       *    *\n\
       * * *       \n\
      * o o *      \n\
* *  *       *  * *\n\
    *    o    *    \n\
   *    o o    *   \n\
    o  o o o  o    \n\
   *  o oKo o  *   \n\
    o  o o o  o    \n\
   *    o o    *   \n\
    *    o    *    \n\
* *  *       *  * *\n\
      * o o *      \n\
       * * *       \n\
*    *       *    *\n\
                   \n\
x *  *       *  * x";

fn initialize_variant<const N: usize>(board: &mut TaflBoard<N>, data: &str) {
    for (j, line) in data.lines().rev().enumerate() {
        for (i, chr) in line.chars().enumerate() {
            let pos = (i, j);
            match chr {
                ' ' => {}
                '*' => {
                    board.pieces[pos] = Some(Piece::Attacker);
                    board.cell_info[pos] = Some(CellInfo::Attacker);
                }
                'o' => {
                    board.pieces[pos] = Some(Piece::Defender);
                    board.cell_info[pos] = Some(CellInfo::Defender);
                }
                'K' => {
                    board.pieces[pos] = Some(Piece::King);
                    board.cell_info[pos] = Some(CellInfo::Castle);

                    board.forbidden_for_pieces[pos] = true;
                    if !board.rules.king_can_return_to_castle {
                        board.forbidden_for_king[pos] = true
                    }
                }
                'x' => {
                    board.cell_info[pos] = Some(CellInfo::Fort);
                    board.forbidden_for_pieces[pos] = true;
                    board.king_victory[pos] = true;
                }
                '\n' => break,
                c => panic!("Invalid char in the variant description: {}", c),
            }
        }
    }
}

fn empty<const N: usize>() -> TaflBoard<N> {
    TaflBoard {
        pieces: SquareGrid::<_, N>::new(None),
        forbidden_for_king: SquareGrid::<_, N>::new(false),
        forbidden_for_pieces: SquareGrid::<_, N>::new(false),
        king_victory: SquareGrid::<_, N>::new(false),
        cell_info: SquareGrid::<_, N>::new(None),
        player: Player::A,
        outcome: None,
        rules: Rules::default(),
    }
}

/// The most popular variant in competitive Hnefatafl.
pub fn copenhagen() -> TaflBoard<11> {
    let mut board = empty();
    initialize_variant(&mut board, CLASSIC_11);
    return board;
}

pub fn brandubh() -> TaflBoard<7> {
    let mut board = empty();
    initialize_variant(&mut board, BRANDUBH_7);
    return board;
}

pub fn tablut() -> TaflBoard<9> {
    let mut board = empty();
    initialize_variant(&mut board, TABLUT_9);
    return board;
}

pub fn line() -> TaflBoard<11> {
    let mut board = empty();
    initialize_variant(&mut board, LINE_11);
    return board;
}

pub fn tawlbwrdd() -> TaflBoard<11> {
    let mut board = empty();
    initialize_variant(&mut board, TAWLBWRDD_11);
    return board;
}

pub fn lewiss() -> TaflBoard<11> {
    let mut board = empty();
    initialize_variant(&mut board, LEWISS_11);
    return board;
}

pub fn parlett() -> TaflBoard<13> {
    let mut board = empty();
    initialize_variant(&mut board, PARLETT_13);
    return board;
}

pub fn damien_walker() -> TaflBoard<15> {
    let mut board = empty();
    initialize_variant(&mut board, DAMIEN_WALKER_15);
    return board;
}

pub fn alea_evangelii() -> TaflBoard<19> {
    let mut board = empty();
    initialize_variant(&mut board, ALEA_EVANGELII_19);
    return board;
}
