use std::env::args;
use std::fs::File;
use std::io::{BufRead, BufReader};

// The robot waypoints are a repeating pattern, always in a fixed order. So we just define it here
// as a single grouping that we can loop around (like a circular buffer).
const WAYPOINTS: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];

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

fn robot_distance(waypoints_pattern: &[char], program: &str) -> u32 {
    let mut distance = 0;
    let mut waypoint_idx = 0;

    for waypoint in program.chars() {
        // We keep moving the waypoint index until we find the waypoint the program wants
        loop {
            // First step is to bump the distance and waypoint_idx
            distance += 1;
            waypoint_idx = (waypoint_idx + 1) % waypoints_pattern.len();

            if waypoints_pattern[waypoint_idx] == waypoint {
                break;
            }
        }
    }

    distance
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn should_wrap_around_waypoints_list() {
        // It always starts on an r, so we need to loop around the WAYPOINTS buffer
        assert_eq!(robot_distance(&WAYPOINTS, "r"), 6);
    }

    #[test]
    fn should_calculate_distances() {
        // Main example
        assert_eq!(robot_distance(&WAYPOINTS, "obbvb"), 16);

        // Additional examples
        assert_eq!(robot_distance(&WAYPOINTS, "roygbv"), 11);
        assert_eq!(robot_distance(&WAYPOINTS, "vbgyor"), 30);
        assert_eq!(robot_distance(&WAYPOINTS, "vvvvvv"), 35);
    }
}
