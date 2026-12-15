use std::str::FromStr;

use board_game::util::direction::{Direction, Orthogonal};
use board_game::util::direction_set::DirectionSet;
use board_game::util::movement::*;
use Orthogonal::*;

#[test]
fn test_move() {
    let mv = OrthogonalMove::new((0, 0), 2, Top);
    assert_eq!(mv.start(), (0, 0));
    assert_eq!(mv.end(), (0, 2));

    let mv = OrthogonalMove::new((0, 0), 2, Right);
    assert_eq!(mv.start(), (0, 0));
    assert_eq!(mv.end(), (2, 0));
}

#[test]
fn test_iter_steps() {
    let mv = OrthogonalMove::new((0, 0), 3, Top);
    assert_eq!(
        mv.intermediate_positions().collect::<Vec<Pair>>(),
        vec![(0, 0), (0, 1), (0, 2), (0, 3)]
    );
}

#[test]
fn test_iter_display_and_read() {
    assert_eq!(OrthogonalMove::new((0, 0), 3, Top).to_string(), "A1-A4");
    assert_eq!(OrthogonalMove::new((1, 1), 3, Right).to_string(), "B2-E2");
    assert_eq!(OrthogonalMove::new((-1, -1), 3, Right).to_string(), "<invalid>");
    assert_eq!(OrthogonalMove::new((0, 0), 3, Left).to_string(), "A1-<invalid>");

    for notation in ["A1-A4", "B2-E2", "K11-K9", "A10-K10"] {
        let mv = Move::<Pair>::from_str(notation).unwrap();
        assert_eq!(mv.to_string(), notation);
    }
    for invalid in ["", "A1", "A1-", "A0-A1", "11-12", "A1-A2-A3", "AA1-A2"] {
        assert!(
            Move::<Pair>::from_str(invalid).is_err(),
            "{:?} should be invalid",
            invalid
        );
    }
}

mod test_direction_set {
    use super::*;
    use Direction::*;

    #[test]
    fn contains() {
        let set = DirectionSet::new([N, S]);
        assert!(set.contains(N));
        assert!(set.contains(S));
        assert!(!set.contains(E));
        assert!(!set.contains(W));
    }

    #[test]
    fn iter() {
        let set = DirectionSet::new([N, S, E, W]);
        assert_eq!(set.into_iter().collect::<Vec<Direction>>(), vec![N, E, S, W]);

        let set = DirectionSet::new([]);
        assert_eq!(set.into_iter().collect::<Vec<Direction>>(), vec![]);
        let set = DirectionSet::new([E, W]);
        assert_eq!(set.into_iter().collect::<Vec<Direction>>(), vec![E, W]);

        let set = DirectionSet::new([N, S]);
        assert_eq!(set.into_iter().collect::<Vec<Direction>>(), vec![N, S]);
        let set = DirectionSet::new([NW, SE]);
        assert_eq!(set.into_iter().collect::<Vec<Direction>>(), vec![SE, NW]);
    }

    #[test]
    fn insert() {
        let mut set = DirectionSet::single(N);
        set.insert(W);
        assert_eq!(set, DirectionSet::new([N, W]));
    }
}
