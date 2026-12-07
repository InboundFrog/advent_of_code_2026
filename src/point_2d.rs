use std::ops;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Point2d {
    pub x: i32,
    pub y: i32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Direction2d {
    pub dx: i32,
    pub dy: i32,
}

// NOTE: Corners for a Rectangle are expected in a clockwise direction, so
//
//   A...B
//   .....
//   .....
//   .....
//   D...C
//
// Otherwise expectations around rotations can fail.
#[derive(Debug, PartialEq)]
pub struct Rectangle {
    pub corner_a: Point2d,
    pub corner_b: Point2d,
    pub corner_c: Point2d,
    pub corner_d: Point2d,
}

impl ops::Add<&Direction2d> for Point2d {
    type Output = Point2d;

    fn add(self, rhs: &Direction2d) -> Self::Output {
        Self {
            x: self.x + rhs.dx,
            y: self.y + rhs.dy,
        }
    }
}

impl Direction2d {
    fn from(edge_start: &Point2d, edge_end: &Point2d) -> Direction2d {
        Direction2d {
            dx: edge_end.x - edge_start.x,
            dy: edge_end.y - edge_start.y,
        }
    }

    fn rotate_90(&self) -> Self {
        // To rotate 90d about the origin, (dx, dy) -> (-dy, dx)
        Direction2d {
            dx: -self.dy,
            dy: self.dx,
        }
    }
}

impl Rectangle {
    pub fn square_from(corner_a: &Point2d, corner_b: &Point2d) -> Self {
        let initial_direction = Direction2d::from(corner_a, corner_b);
        let rotated_direction = initial_direction.rotate_90();

        let corner_a = *corner_a;
        let corner_b = *corner_b;
        let corner_c = corner_b + &rotated_direction;
        let corner_d = corner_a + &rotated_direction;

        Rectangle {
            corner_a,
            corner_b,
            corner_c,
            corner_d,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::rstest;

    #[rstest]
    #[case::x_axis_only(
        Point2d { x: 0, y: 0 },
        Point2d { x: 4, y: 0 },
        Direction2d { dx: 4, dy: 0 },
    )]
    #[case::x_axis_only_inverted(
        Point2d { x: 4, y: 0 },
        Point2d { x: 0, y: 0 },
        Direction2d { dx: -4, dy: 0 },
    )]
    #[case::y_axis_only(
        Point2d { x: 0, y: 0 },
        Point2d { x: 0, y: 4 },
        Direction2d { dx: 0, dy: 4 },
    )]
    #[case::y_axis_only_inverted(
        Point2d { x: 0, y: 4 },
        Point2d { x: 0, y: 0 },
        Direction2d { dx: 0, dy: -4 },
    )]
    #[case::x_axis_only_inverted(
        Point2d { x: 4, y: 0 },
        Point2d { x: 0, y: 0 },
        Direction2d { dx: -4, dy: 0 },
    )]
    #[case::edge_across_two_rows(
        Point2d { x: 1, y: 0 },
        Point2d { x: 4, y: 1 },
        Direction2d { dx: 3, dy: 1 },
    )]
    fn should_return_a_direction_vector_from_a_given_edge_pair(
        #[case] edge_start: Point2d,
        #[case] edge_end: Point2d,
        #[case] direction: Direction2d,
    ) {
        let result = Direction2d::from(&edge_start, &edge_end);

        assert_eq!(result, direction);
    }

    #[rstest]
    #[case::across_x_axis(
        Point2d { x: 0, y: 0 },
        Direction2d { dx: 4, dy: 0 },
        Point2d { x: 4, y: 0 },
    )]
    #[case::backwards_across_x_axis(
        Point2d { x: 4, y: 0 },
        Direction2d { dx: -4, dy: 0 },
        Point2d { x: 0, y: 0 },
    )]
    #[case::down_y_axis(
        Point2d { x: 0, y: 0 },
        Direction2d { dx: 0, dy: 4 },
        Point2d { x: 0, y: 4 },
    )]
    #[case::up_y_axis(
        Point2d { x: 0, y: 4 },
        Direction2d { dx: 0, dy: -4 },
        Point2d { x: 0, y: 0 },
    )]
    #[case::move_across_rows(
        Point2d { x: 1, y: 3 },
        Direction2d { dx: 3, dy: 4 },
        Point2d { x: 4, y: 7 },
    )]
    fn should_return_a_point_when_adding_a_direction_to_another_point(
        #[case] point: Point2d,
        #[case] direction: Direction2d,
        #[case] expected: Point2d,
    ) {
        let result = point + &direction;
        assert_eq!(result, expected);
    }

    #[rstest]
    // NOTE: Corners for a Rectangle are expected in a clockwise direction
    #[case(
        // We're forming the square manually from the top edge in the below example
        //
        // #...#
        // .....
        // .....
        // .....
        // #...#
        Point2d { x: 0, y: 0 },
        Point2d { x: 4, y: 0 },
        Rectangle {
            corner_a: Point2d { x: 0, y: 0 },
            corner_b: Point2d { x: 4, y: 0 },
            corner_c: Point2d { x: 4, y: 4 },
            corner_d: Point2d { x: 0, y: 4 },
            },
    )]
    #[case(
        // We're forming the square manually from the top edge in the below example
        //
        // .#...
        // ....#
        // .....
        // #....
        // ...#.
        Point2d { x: 1, y: 0 },
        Point2d { x: 4, y: 1 },
        Rectangle {
            corner_a: Point2d { x: 1, y: 0 },
            corner_b: Point2d { x: 4, y: 1 },
            corner_c: Point2d { x: 3, y: 4 },
            corner_d: Point2d { x: 0, y: 3 },
        },
    )]
    fn should_return_a_rectangle_formed_by_four_rotated_edges(
        #[case] corner_a: Point2d,
        #[case] corner_b: Point2d,
        #[case] expected: Rectangle,
    ) {
        let result = Rectangle::square_from(&corner_a, &corner_b);

        assert_eq!(result, expected);
    }
}
