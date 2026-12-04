use anyhow::{Result, bail};
use std::cmp::min;
use std::env::args;
use std::fs::File;
use std::io::{BufRead, BufReader};

// The minimum size we'll allow for a square in the map
const MIN_SQUARE_SIZE: usize = 2;

struct Point2d {
    x: usize,
    y: usize,
}

// Normally a boundary of top_left and bottom_right would suffice, but we're also going to rotate
// squares to see if they satisfy the forest square questions (tree at each corner).
struct Rectangle {
    top_left: Point2d,
    top_right: Point2d,
    bottom_left: Point2d,
    bottom_right: Point2d,
}

impl Point2d {
    fn new(x: usize, y: usize) -> Self {
        Point2d { x, y }
    }
}

impl Rectangle {
    fn new(
        top_left: Point2d,
        top_right: Point2d,
        bottom_left: Point2d,
        bottom_right: Point2d,
    ) -> Self {
        Rectangle {
            top_left,
            top_right,
            bottom_left,
            bottom_right,
        }
    }

    fn square(origin_x: usize, origin_y: usize, side_length: usize) -> Self {
        Self::new(
            Point2d::new(origin_x, origin_y),
            Point2d::new(origin_x + side_length - 1, origin_y),
            Point2d::new(origin_x, origin_y + side_length - 1),
            Point2d::new(origin_x + side_length - 1, origin_y + side_length - 1),
        )
    }
}

fn main() {
    let input_path = args().nth(1).expect("You must specify the inputs file");
    let file = File::open(input_path).expect("Unable to open inputs file");
    let owned_lines: Vec<String> = BufReader::new(file)
        .lines()
        .map(|line| line.expect("Unable to read the inputs fully"))
        .map(|line| line.trim().to_string())
        .collect();
    let map_lines: Vec<&str> = owned_lines.iter().map(String::as_str).collect();

    let (normal_squares, rotated_squares) = find_map_forest_squares(&map_lines, MIN_SQUARE_SIZE).unwrap();
    println!("Squares: {normal_squares}");
    println!("Rotated squares: {rotated_squares}");
    println!("Total squares: {}", normal_squares + rotated_squares);
}

fn find_map_forest_squares(map: &[&str], min_square_size: usize) -> Result<(u32, u32)> {
    // A forest square is essentially four equidistant points that have a tree on each corner.
    // We don't care whether there are trees on the lines _between_ those corners, just that the
    // corners have a tree on each of them.
    //
    // For this we use a sliding square size from each point. e.g. if our map is:
    //       0 1 2 3 4
    //       ---------
    //   0 | # . . . #
    //   1 | . . . . .
    //   2 | . . . . .
    //   3 | . . . . .
    //   4 | # . . . #
    //
    // Our maximum square side is 5, and we're assuming 1x1 squares are not legitimate (no
    // point-squares). So we'd start at (0, 0) and have a set of expanding point checks of:
    //   (0, 0) (0, 1) (1, 0) (1, 1) - 2x2 Square
    //   (0, 0) (0, 2) (2, 0) (2, 2) - 3x3 Square
    //   (0, 0) (0, 3) (3, 0) (3, 3) - 4x4 Square
    //   (0, 0) (0, 4) (4, 0) (4, 4) - 5x5 Square
    //
    // Then the window slides right by one to have its top-left at (0, 1). This follows the same
    // pattern but can only expand to a 4x4 square.
    // We repeat until we can no longer form a square with its top-left on row 0
    // We then drop down to row 1 and repeat the process. Again we're limited to 4x4 square because,
    // while we could fit a square of side 5 _across_, we can only fit a square of side 4 _down_.
    // This pattern of sliding the starting point right, then down repeats until we can no longer
    // move right or down.
    let (rows, columns) = determine_map_dimensions(map, min_square_size)?;
    let mut normal_squares = 0;
    let mut _rotated_squares = 0;

    let _map_boundary = Rectangle::new(
        Point2d::new(0, 0),
        Point2d::new(columns - 1, 0),
        Point2d::new(0, rows - 1),
        Point2d::new(columns - 1, rows - 1),
    );

    for starting_row in 0..(rows - min_square_size + 1) {
        for starting_col in 0..(columns - min_square_size + 1) {
            let max_side_len = min(rows - starting_row, columns - starting_col);

            // Fast fail. if the origin cell is not a forest it does not matter what the rest of the
            // square looks like.
            if !is_forest_cell(map, starting_col, starting_row) {
                continue;
            }

            // From this starting position, we expand our square until it no longer fits either
            // across, or down.
            for side_length in min_square_size..=max_side_len {
                // TODO Loop over this for the transforms (e.g. rotated squares) in Puzzle 2
                let map_square = Rectangle::square(starting_col, starting_row, side_length);
                if is_forest_square(map, &map_square) {
                    // We have a forest square!
                    normal_squares += 1;
                }

                // Now rotate the square up to just shy of 90d right. Why just shy? because a 90d
                // rotation would actually put is in the square exactly side_length units left of
                // the current square. So we'd be double counting.

                // TODO Figure out how many steps are needed per side_length square to rotate to
                //      _just_ before 90d
            }
        }
    }

    Ok((normal_squares, _rotated_squares))
}

fn is_forest_square(map: &[&str], square: &Rectangle) -> bool {
    has_forest_at_point(map, &square.top_left)
        && has_forest_at_point(map, &square.top_right)
        && has_forest_at_point(map, &square.bottom_left)
        && has_forest_at_point(map, &square.bottom_right)
}

#[inline]
fn has_forest_at_point(map: &[&str], point: &Point2d) -> bool {
    is_forest_cell(map, point.x, point.y)
}

#[inline]
fn is_forest_cell(map: &[&str], col: usize, row: usize) -> bool {
    map[row].as_bytes()[col] == b'#'
}

fn determine_map_dimensions(map: &[&str], min_square_size: usize) -> Result<(usize, usize)> {
    if min_square_size < 2 {
        bail!("minimum square size must be at least 2");
    }

    if map.len() < min_square_size {
        bail!("Map must have _at least_ {min_square_size} rows");
    }

    let rows = map.len();
    let columns = map[0].len();
    if !map.iter().all(|row| row.len() == columns) {
        bail!("All rows must have the same number of columns");
    }
    if columns < min_square_size {
        bail!("Map must have _at least_ {min_square_size} columns");
    }

    Ok((rows, columns))
}

#[cfg(test)]
mod tests {
    use crate::{MIN_SQUARE_SIZE, determine_map_dimensions, find_map_forest_squares};
    use rstest::rstest;

    #[test]
    fn map_should_be_rejected_if_not_all_rows_are_the_same_length() {
        let result = determine_map_dimensions(&["..", "...", ".."], 2);
        assert!(
            result.is_err(),
            "Maps with inconsistent column lengths should be rejected"
        );
        assert_eq!(
            result.unwrap_err().to_string(),
            "All rows must have the same number of columns"
        );
    }

    #[test]
    fn map_should_be_rejected_if_rows_is_less_than_min_square_size() {
        let result = determine_map_dimensions(&["...", "..."], 3);
        assert!(result.is_err());
        assert_eq!(
            result.unwrap_err().to_string(),
            "Map must have _at least_ 3 rows"
        );
    }

    #[test]
    fn map_should_be_rejected_if_columns_is_less_than_min_square_size() {
        let result = determine_map_dimensions(&["..", "..", ".."], 3);
        assert!(result.is_err());
        assert_eq!(
            result.unwrap_err().to_string(),
            "Map must have _at least_ 3 columns"
        );
    }

    #[test]
    fn should_accept_a_map_that_fits_a_single_square_of_the_minimum_size() {
        let result = determine_map_dimensions(&["...", "...", "..."], 3);
        assert!(result.is_ok(), "Valid maps should not be rejected");
        let (rows, columns) = result.unwrap();
        assert_eq!(rows, 3);
        assert_eq!(columns, 3);
    }

    #[test]
    fn should_accept_valid_maps_that_are_wider_than_they_are_long() {
        let result = determine_map_dimensions(&["....", "...."], 2);
        assert!(result.is_ok(), "Valid maps should not be rejected");
        let (rows, columns) = result.unwrap();
        assert_eq!(rows, 2);
        assert_eq!(columns, 4);
    }

    #[test]
    fn should_accept_valid_maps_that_are_longer_than_they_are_wide() {
        let result = determine_map_dimensions(&["..", "..", ".."], 2);
        assert!(result.is_ok(), "Valid maps should not be rejected");
        let (rows, columns) = result.unwrap();
        assert_eq!(rows, 3);
        assert_eq!(columns, 2);
    }

    #[test]
    fn should_accept_a_map_that_fits_a_single_square_of_minimum_size() {
        // The minimum square size allows us to configure what we want the minimum considered
        // forest square to be. By default, this would be 2, but you never know what the AoC people
        // will do.
        let result = determine_map_dimensions(&["..", ".."], 2);
        assert!(result.is_ok(), "Valid maps should not be rejected");
        let (rows, columns) = result.unwrap();
        assert_eq!(rows, 2);
        assert_eq!(columns, 2);
    }

    #[test]
    fn should_not_allow_minimum_square_size_of_less_than_two() {
        let result = determine_map_dimensions(&["..", ".."], 1);
        assert!(
            result.is_err(),
            "Squares smaller than 2x2 are not considered valid"
        );
    }

    #[test]
    fn should_return_one_for_map_of_minimum_square_size() {
        let result = find_map_forest_squares(&["##", "##"], 2);
        assert!(result.is_ok(), "Valid maps should not be rejected");

        // In this test, we don't care about rotated squares
        let (normal_squares, _) = result.unwrap();
        assert_eq!(normal_squares, 1);
    }

    #[rstest]
    #[case(&[".#", "##"])]
    #[case(&["#.", "##"])]
    #[case(&["##", ".#"])]
    #[case(&["##", "#."])]
    #[case(&["..", "##"])]
    #[case(&["##", ".."])]
    #[case(&[".#", ".#"])]
    #[case(&["#.", "#."])]
    fn should_not_include_incomplete_squares(#[case] map_test: &[&str]) {
        let result = find_map_forest_squares(map_test, MIN_SQUARE_SIZE);
        assert!(result.is_ok(), "Valid maps should not be rejected");

        // In this test, we don't care about rotated squares
        let (normal_squares, _) = result.unwrap();
        assert_eq!(normal_squares, 0);
    }

    #[rstest]
    #[case::top_left(&[
        "##..",
        "##..",
        "....",
        "....",
    ])]
    #[case::top_middle(&[
        ".##.",
        ".##.",
        "....",
        "....",
    ])]
    #[case::top_right(&[
        "..##",
        "..##",
        "....",
        "....",
    ])]
    #[case::middle_right(&[
        "....",
        "..##",
        "..##",
        "....",
    ])]
    #[case::bottom_right(&[
        "....",
        "....",
        "..##",
        "..##",
    ])]
    #[case::bottom_middle(&[
        "....",
        "....",
        ".##.",
        ".##.",
    ])]
    #[case::bottom_left(&[
        "....",
        "....",
        "##..",
        "##..",
    ])]
    #[case::middle_left(&[
        "....",
        "##..",
        "##..",
        "....",
    ])]
    #[case::centered(&[
        "....",
        ".##.",
        ".##.",
        "....",
    ])]
    fn should_return_one_for_map_that_only_has_a_single_min_sized_square_spread_across_it(
        #[case] map_case: &[&str],
    ) {
        let result = find_map_forest_squares(map_case, MIN_SQUARE_SIZE);
        assert!(result.is_ok(), "Valid maps should not be rejected");

        // In this test, we don't care about rotated squares
        let (normal_squares, _) = result.unwrap();
        assert_eq!(normal_squares, 1);
    }

    #[rstest]
    #[case(
        &[
            "#...#",
            ".....",
            ".....",
            ".....",
            "#...#",
        ], 1
    )]
    #[case(
        &[
            ".#..#",
            ".....",
            ".....",
            ".#..#",
            ".....",
        ], 1
    )]
    #[case(
        &[
            ".....",
            ".....",
            ".##..",
            ".##..",
            ".....",
        ], 1
    )]
    #[case(
        &[
            "#.###",
            ".##.#",
            "##.##",
            ".#.#.",
            ".##.#",
        ], 1
    )]
    #[case(
        &[
            "#..#",
            ".##.",
            ".##.",
            "#..#",
        ], 2
    )]
    #[case(
        &[
            "#...#",
            ".....",
            "..#.#",
            ".....",
            "#.#.#",
        ], 2
    )]
    #[case(
        &[
            "#...#..",
            ".......",
            "..#...#",
            ".......",
            "#...#..",
            ".......",
            "..#...#",
        ], 2
    )]
    #[case(
        &[
            ".##..",
            ".##.#",
            ".....",
            "#.##.",
            "..##.",
        ], 2
    )]
    #[case(
        &[
            "#.#.#",
            ".....",
            "#.#.#",
            ".....",
            "#.#.#",
        ], 5
    )]
    #[case(
        &[
            "#####",
            "#####",
            "#####",
            "#####",
            "#####",
        ], 30
    )]
    fn should_match_aoc_examples(#[case] map_case: &[&str], #[case] expected_squares: u32) {
        let result = find_map_forest_squares(map_case, MIN_SQUARE_SIZE);
        assert!(result.is_ok(), "Valid maps should not be rejected");

        // In this test, we don't care about rotated squares
        let (normal_squares, _) = result.unwrap();
        assert_eq!(normal_squares, expected_squares);
    }
}
