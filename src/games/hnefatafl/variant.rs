use crate::util::square_grid::SquareGrid;

use super::{CellInfo, Coord, Piece, Rules, TaflBoard};

// Do not end these lines with `\n\`: it also removes the spaces that start the next line.
const CLASSIC_11: &str = "\
x  *****  x
     *     
           
*    o    *
*   ooo   *
** ooKoo **
*   ooo   *
*    o    *
           
     *     
x  *****  x";

const BRANDUBH_7: &str = "\
x  *  x
   *   
   o   
**oKo**
   o   
   *   
x  *  x";

// Saami
const TABLUT_9: &str = "\
x  ***  x
    *    
    o    
*   o   *
**ooKoo**
*   o   *
    o    
    *    
x  ***  x";

const LINE_11: &str = "\
x  *****  x
     *     
     o     
*    o    *
*    o    *
**oooKooo**
*    o    *
*    o    *
     o     
     *     
x  *****  x";

const TAWLBWRDD_11: &str = "\
x   ***   x
    * *    
     *     
     o     
**  ooo  **
* *ooKoo* *
**  ooo  **
     o     
     *     
    * *    
x   ***   x";

const LEWISS_11: &str = "\
x   ***   x
    ***    
     o     
     o     
**   o   **
**oooKooo**
**   o   **
     o     
     o     
    ***    
x   ***   x";

const PARLETT_13: &str = "\
x   *****   x
     * *     
      *      
      o      
*   o   o   *
**   ooo   **
* *o oKo o* *
**   ooo   **
*   o   o   *
      o      
      *      
     * *     
x   *****   x";

const DAMIEN_WALKER_15: &str = "\
x    *****    x
      ***      
       *       
       *       
       o       
*     ooo     *
**   o o o   **
****oooKooo****
**   o o o   **
*     ooo     *
       o       
       *       
       *       
      ***      
x    *****    x";

const ALEA_EVANGELII_19: &str = "\
x *  *       *  * x
                   
*    *       *    *
       * * *       
      * o o *      
* *  *       *  * *
    *    o    *    
   *    o o    *   
    o  o o o  o    
   *  o oKo o  *   
    o  o o o  o    
   *    o o    *   
    *    o    *    
* *  *       *  * *
      * o o *      
       * * *       
*    *       *    *
                   
x *  *       *  * x";

/// Read the position of the pieces from a board representation, one row per line.
pub(super) fn parse_pieces<const N: usize>(data: &str) -> SquareGrid<Option<Piece>, N> {
    let mut pieces = SquareGrid::<_, N>::new(None);
    for (pos, chr) in chars::<N>(data) {
        pieces[pos] = match chr {
            '*' => Some(Piece::Attacker),
            'o' => Some(Piece::Defender),
            'K' => Some(Piece::King),
            _ => None,
        }
    }
    pieces
}

/// Iterate over each non-empty character and its position. The first line is the top row.
fn chars<const N: usize>(data: &str) -> impl Iterator<Item = (Coord<N>, char)> + '_ {
    assert_eq!(data.lines().count(), N, "wrong number of rows");
    assert!(data.lines().all(|line| line.len() <= N), "wrong number of columns");
    data.lines().rev().enumerate().flat_map(|(y, line)| {
        line.chars()
            .enumerate()
            .filter(|(_, chr)| *chr != ' ')
            .map(move |(x, chr)| (Coord::<N>::from_xy(x, y), chr))
    })
}

/// Create the initial board of a variant. The king starts in the castle and `x` represents the forts.
fn new_variant<const N: usize>(data: &str, rules: Rules) -> TaflBoard<N> {
    let mut board = TaflBoard {
        pieces: parse_pieces(data),
        forbidden_for_king: SquareGrid::<_, N>::new(false),
        forbidden_for_pieces: SquareGrid::<_, N>::new(false),
        king_victory: SquareGrid::<_, N>::new(false),
        cell_info: SquareGrid::<_, N>::new(None),
        player: rules.starting_side,
        outcome: None,
        rules,
        history: vec![],
    };

    for (pos, chr) in chars::<N>(data) {
        match chr {
            '*' => board.cell_info[pos] = Some(CellInfo::Attacker),
            'o' => board.cell_info[pos] = Some(CellInfo::Defender),
            'K' => {
                board.cell_info[pos] = Some(CellInfo::Castle);
                board.forbidden_for_pieces[pos] = true;
                board.forbidden_for_king[pos] = !board.rules.king_can_return_to_castle;
            }
            'x' => {
                board.cell_info[pos] = Some(CellInfo::Fort);
                board.forbidden_for_pieces[pos] = true;
                board.king_victory[pos] = board.rules.escape_forts;
            }
            c => panic!("Invalid char in the variant description: {}", c),
        }
    }
    if board.rules.escape_edges {
        for i in 0..N {
            for pos in [(i, 0), (i, N - 1), (0, i), (N - 1, i)] {
                board.king_victory[pos] = true;
            }
        }
    }
    board
}

/// The most popular variant in competitive Hnefatafl.
pub fn copenhagen() -> TaflBoard<11> {
    new_variant(CLASSIC_11, Rules::copenhagen())
}

pub fn brandubh() -> TaflBoard<7> {
    new_variant(BRANDUBH_7, Rules::default())
}

pub fn tablut() -> TaflBoard<9> {
    new_variant(TABLUT_9, Rules::default())
}

pub fn line() -> TaflBoard<11> {
    new_variant(LINE_11, Rules::default())
}

pub fn tawlbwrdd() -> TaflBoard<11> {
    new_variant(TAWLBWRDD_11, Rules::default())
}

pub fn lewiss() -> TaflBoard<11> {
    new_variant(LEWISS_11, Rules::default())
}

pub fn parlett() -> TaflBoard<13> {
    new_variant(PARLETT_13, Rules::default())
}

pub fn damien_walker() -> TaflBoard<15> {
    new_variant(DAMIEN_WALKER_15, Rules::default())
}

pub fn alea_evangelii() -> TaflBoard<19> {
    new_variant(ALEA_EVANGELII_19, Rules::default())
}
