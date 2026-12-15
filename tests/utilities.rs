use crate::util::movement::*;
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
    assert_eq!(OrthogonalMove::new((0, 0), 3, Left).to_string(), "<invalid>");
}

#[cfg(test)]
mod test_direction_set {
    use super::Direction::*;
    use super::*;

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
        assert_eq!(set.into_iter().collect::<Vec<Direction>>(), vec![N, W, S, E]);

        let set = DirectionSet::new([]);
        assert_eq!(set.into_iter().collect::<Vec<Direction>>(), vec![]);
        let set = DirectionSet::new([E, W]);
        assert_eq!(set.into_iter().collect::<Vec<Direction>>(), vec![W, E]);

        let set = DirectionSet::new([N, S]);
        assert_eq!(set.into_iter().collect::<Vec<Direction>>(), vec![N, S]);
    }
}
