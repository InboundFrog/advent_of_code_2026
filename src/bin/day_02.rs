use std::env::args;
use std::fs::File;
use std::io::{BufRead, BufReader};

// The robot waypoints are a repeating pattern, always in a fixed order. So we just define it here
// as a single grouping that we can loop around (like a circular buffer).
const WAYPOINTS: &str = "roygbv";

fn main() {
    let input_path = args().nth(1).expect("You must specify the inputs file");
    let file = File::open(input_path).expect("Unable to open inputs file");
    let mut reader = BufReader::new(file);
    let mut program = String::new();
    reader.read_line(&mut program).expect("Unable to read input program");
    let program = program.trim();

    let distance = robot_distance(&WAYPOINTS, program);
    println!("Distance: {}", distance);
}

fn robot_distance(waypoints_pattern: &str, program: &str) -> usize {
    let waypoint_count = waypoints_pattern.len();
    let mut distance = 0;
    let mut current_idx = 0;

    for waypoint in program.chars() {
        let next_idx = waypoint_idx(WAYPOINTS, &waypoint);
        distance += waypoint_distance(waypoint_count, current_idx, next_idx);
        current_idx = next_idx;
    }

    distance
}

#[inline]
fn waypoint_idx(waypoints_pattern: &str, waypoint: &char) -> usize {
    waypoints_pattern.find(*waypoint).expect("Program contains invalid waypoint")
}

#[inline]
fn waypoint_distance(waypoints_total: usize, idx_current: usize, idx_next: usize) -> usize {
    (idx_next + waypoints_total - idx_current - 1) % waypoints_total + 1
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn should_wrap_around_waypoints_list() {
        // It always starts on an r, so we need to loop around the WAYPOINTS buffer
        assert_eq!(robot_distance(WAYPOINTS, "r"), 6);
    }

    #[test]
    fn should_calculate_distances() {
        // Main example
        assert_eq!(robot_distance(WAYPOINTS, "obbvb"), 16);

        // Additional examples
        assert_eq!(robot_distance(WAYPOINTS, "roygbv"), 11);
        assert_eq!(robot_distance(WAYPOINTS, "vbgyor"), 30);
        assert_eq!(robot_distance(WAYPOINTS, "vvvvvv"), 35);
    }
}
