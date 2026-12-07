use anyhow::{Result, bail};
use std::env::args;
use std::fs::File;
use std::io::{BufRead, BufReader};

use advent_of_code_2026::point_2d::{Point2d, Rectangle};

// The minimum size we'll allow for a square in the map
const MIN_SQUARE_SIZE: usize = 2;

fn main() {
    let input_path = args().nth(1).expect("You must specify the inputs file");
    let file = File::open(input_path).expect("Unable to open inputs file");
    let owned_lines: Vec<String> = BufReader::new(file)
        .lines()
        .map(|line| line.expect("Unable to read the inputs fully"))
        .map(|line| line.trim().to_string())
        .collect();
    let map: Vec<&str> = owned_lines.iter().map(String::as_str).collect();
    let (normal_squares, rotated_squares) = find_forest_squares(&map, MIN_SQUARE_SIZE).unwrap();
    println!("Squares: {normal_squares}");
    println!("Rotated squares: {rotated_squares}");
    println!("Total squares: {}", normal_squares + rotated_squares);
}

fn find_forest_squares(
    map: &[&str],
    min_square_size: usize,
) -> Result<(u32, u32)> {
    // First, identify where all the trees are
    let tree_locations: Vec<Vec<Point2d>> = find_trees(map);
    find_map_forest_squares(map, &tree_locations, min_square_size)
}

fn find_trees(map: &[&str]) -> Vec<Vec<Point2d>> {
    map.iter()
        .enumerate()
        .map(|(y_pos, &line)| {
            line.chars().enumerate()
                .filter_map(move |(x_pos, c)| if c == '#' { Some(Point2d::new(x_pos.try_into().unwrap(), y_pos.try_into().unwrap())) } else { None })
                .collect()
        })
        .collect()
}

fn find_map_forest_squares(
    map: &[&str],
    tree_locations: &[Vec<Point2d>],
    min_square_size: usize
) -> Result<(u32, u32)> {
    // Figure out how big our map is, and whether it's appropriately formed
    let (rows, columns) = determine_map_dimensions(map, min_square_size)?;
    let boundary = Rectangle::from(
        &Point2d::new(0, 0),
        &Point2d::new(columns as i32 - 1, rows as i32 - 1)
    );
    let mut non_rotated_squares: u32 = 0;
    let mut rotated_squares: u32 = 0;

    for (idx_row, row) in tree_locations.iter().enumerate() {
        for corner_a in row.iter() {
            // Now we need to search for trees to the right of us to form squares with
            for edge_rows_onwards in tree_locations.iter().skip(idx_row) {
                // Each square is counted once: from corner A, with edge A→B where dx > 0 and
                // dy ≥ 0. Rows above A are skipped; trees at or left of A's column are skipped.
                for corner_b in edge_rows_onwards.iter() {
                    if corner_b.x <= corner_a.x {
                        // corner_b starts before corner_a, so we don't consider it. The square it
                        // forms would have had a corner_a up and left of us, or if we're the first
                        // row it would be out of bounds.
                        // Alternatively, corner_a -> corner_b forms the right edge (vertical) of a
                        // square directly to our left, so we _can't_ count it.
                        continue;
                    }

                    let edge_length = corner_a.coarse_edge_size_with(corner_b);
                    if edge_length < min_square_size {
                        // Edge size is too short
                        continue;
                    }

                    let potential_forest_square = Rectangle::square_from(corner_a, corner_b);

                    // We already know corner_a and corner_b have forests, so check the others
                    let is_forest_square = has_forest_at_point(map, &boundary, &potential_forest_square.corner_c)
                        && has_forest_at_point(map, &boundary, &potential_forest_square.corner_d);

                    if is_forest_square {
                        // if corner_a.y and corner_b.y are the same, they actually form a legacy
                        // square (Part 1).
                        if corner_a.y == corner_b.y {
                            non_rotated_squares += 1;
                        } else {
                            rotated_squares += 1;
                        }

                        #[cfg(feature = "debug-map")]
                        display_found_square(map, &potential_forest_square);
                    }
                }
            }
        }
    }

    Ok((non_rotated_squares, rotated_squares))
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

fn has_forest_at_point(
    map: &[&str],
    boundary: &Rectangle,
    point: &Point2d,
) -> bool {
    if point.x < boundary.corner_a.x || point.y < boundary.corner_a.y {
        // We're outside allowed boundaries
        return false;
    }

    if point.x > boundary.corner_c.x || point.y > boundary.corner_c.y {
        // We're outside allowed boundaries
        return false;
    }

    map[point.y as usize].as_bytes()[point.x as usize] == b'#'
}

#[cfg(feature = "debug-map")]
fn display_found_square(map: &[&str], square: &Rectangle) {
    // Convert to grid
    let mut grid: Vec<Vec<u8>> = map.iter().map(|row| row.as_bytes().to_vec()).collect();

    // We _know_ the grid points exist - and this is debug only, so go for it
    unsafe {
        *(grid.get_unchecked_mut(square.corner_a.y as usize).get_unchecked_mut(square.corner_a.x as usize)) = b'*';
        *(grid.get_unchecked_mut(square.corner_b.y as usize).get_unchecked_mut(square.corner_b.x as usize)) = b'*';
        *(grid.get_unchecked_mut(square.corner_c.y as usize).get_unchecked_mut(square.corner_c.x as usize)) = b'*';
        *(grid.get_unchecked_mut(square.corner_d.y as usize).get_unchecked_mut(square.corner_d.x as usize)) = b'*';
    }

    // Now form back into a string and show!
    println!("Map with AB edge: {:?}-{:?}", square.corner_a, square.corner_b);
    println!("----------------------------------------------------");
    grid.into_iter()
        .map(|row| String::from_utf8(row).expect("Found invalid UTF-8"))
        .for_each(|row| println!("{}", row));
    println!("----------------------------------------------------");
}

#[cfg(test)]
mod tests {
    //     use crate::{MIN_SQUARE_SIZE, determine_map_dimensions, find_map_forest_squares};
    use super::*;
    use advent_of_code_2026::point_2d::Point2d;
    use rstest::rstest;

    #[rstest]
        #[case(
            &[
                "#...#",
                ".....",
                "..#.#",
                ".....",
                "#.#.#",
            ],
            vec![
                vec![
                    Point2d::new(0, 0),
                    Point2d::new(4, 0),
                ],
                vec![],
                vec![
                    Point2d::new(2, 2),

                    Point2d::new(4, 2),
                ],
                vec![],
                vec![
                    Point2d::new(0, 4),
                    Point2d::new(2, 4),
                    Point2d::new(4, 4),
                ]
            ],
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
            ],
            vec![
                vec![
                    Point2d::new(0, 0),
                    Point2d::new(4, 0),
                ],
                vec![],
                vec![
                    Point2d::new(2, 2),
                    Point2d::new(6, 2),
                ],
                vec![],
                vec![
                    Point2d::new(0, 4),
                    Point2d::new(4, 4),
                ],
                vec![],
                vec![
                    Point2d::new(2, 6),
                    Point2d::new(6, 6),
                ]
            ],
        )]

    fn should_return_location_of_each_tree_per_map_line(
        #[case] map: &[&str],
        #[case] expected_points: Vec<Vec<Point2d>>,
    ) {
        let result = find_trees(map);
        assert_eq!(result, expected_points);
    }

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
        let result = find_forest_squares(&["##", "##"], 2);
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
        let result = find_forest_squares(map_test, MIN_SQUARE_SIZE);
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
        let result = find_forest_squares(map_case, MIN_SQUARE_SIZE);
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
        ], 1, 0
    )]
    #[case(
        &[
            ".#..#",
            ".....",
            ".....",
            ".#..#",
            ".....",
        ], 1, 0
    )]
    #[case(
        &[
            ".....",
            ".....",
            ".##..",
            ".##..",
            ".....",
        ], 1,  0
    )]
    #[case(
        &[
            "#.###",
            ".##.#",
            "##.##",
            ".#.#.",
            ".##.#",
        ], 1, 4
    )]
    #[case(
        &[
            ".#...",
            "....#",
            ".....",
            "#....",
            "...#.",
        ], 0, 1
    )]
    #[case(
        &[
            "..#..",
            ".....",
            "#...#",
            ".....",
            "..#..",
        ], 0, 1
    )]
    #[case(
        &[
            "....#..",
            ".......",
            "#......",
            ".......",
            "......#",
            ".......",
            "..#....",
        ], 0, 1
    )]
    #[case(
        &[
            "#..#",
            ".##.",
            ".##.",
            "#..#",
        ], 2, 0
    )]
    #[case(
        &[
            "#...#",
            ".....",
            "..#.#",
            ".....",
            "#.#.#",
        ], 2, 0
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
        ], 2, 2
    )]
    #[case(
        &[
            ".##..",
            ".##.#",
            ".....",
            "#.##.",
            "..##.",
        ], 2, 1
    )]
    #[case(
        &[
            "#.#.#",
            ".....",
            "#.#.#",
            ".....",
            "#.#.#",
        ], 5, 1
    )]
    #[case(
        &[
            "#..#..#",
            ".......",
            ".......",
            "#..#..#",
            ".......",
            ".......",
            "#..#..#",
        ], 5, 1
    )]
    #[case(
        &[
            "..#....",
            "....#..",
            ".#....#",
            "...#...",
            "#....#.",
            "..#....",
            "....#..",
        ], 0, 6
    )]
    #[case(
        &[
            "#####",
            "#####",
            "#####",
            "#####",
            "#####",
        ], 30, 20
    )]
    #[case(
        &[
            "#######",
            "#######",
            "#######",
            "#######",
            "#######",
            "#######",
            "#######",
        ], 91, 105
    )]
    fn should_match_aoc_examples(
        #[case] map_case: &[&str],
        #[case] expected_normal_squares: u32,
        #[case] expected_rotated_squares: u32,
    ) {
        let result = find_forest_squares(map_case, MIN_SQUARE_SIZE);
        assert!(result.is_ok(), "Valid maps should not be rejected");

        // In this test, we don't care about rotated squares
        let (normal_squares, rotated_squares) = result.unwrap();
        assert_eq!(normal_squares, expected_normal_squares);
        assert_eq!(rotated_squares, expected_rotated_squares);
    }
}
