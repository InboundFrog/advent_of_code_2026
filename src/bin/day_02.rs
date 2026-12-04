use std::collections::HashMap;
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

    let distance = robot_distance(WAYPOINTS, program);
    println!("Distance: {}", distance);
    let optimised_program = optimise_for_distance(WAYPOINTS, program);
    let distance = robot_distance(WAYPOINTS, &optimised_program);
    println!("Optimised Distance: {}", distance);
    println!("Optimised Program: {}", optimised_program);
}

fn optimise_for_distance(waypoints_pattern: &str, program: &str) -> String {
    // The most distance we can extract is from a waypoint to the same waypoint type.
    // e.g. r -> r, o -> o, etc. That jumps the full distance of the waypoint pattern.
    // The next best is whatever available program waypoint target is the furthest.
    // So, we only need to know which waypoints are targeted, and how many of them are there
    let mut program_waypoints: HashMap<char, usize> = HashMap::new();
    for waypoint in program.chars() {
        *program_waypoints.entry(waypoint).or_insert(0) += 1;
    }

    let mut optimised_program = String::with_capacity(program_waypoints.len());
    let mut idx_current = 0;
    loop {
        // Find the next unique waypoint furthest from the current
        let mut next_waypoint = waypoints_pattern.chars().next().expect("Waypoint pattern cannot be empty");
        let mut next_idx = 0;
        let mut next_distance = 0;

        // Find the next furthest waypoint
        for waypoint in program_waypoints.keys() {
            let idx = waypoint_idx(waypoints_pattern, waypoint);
            let distance = waypoint_distance(waypoints_pattern.len(), idx_current, idx);

            if distance > next_distance {
                next_distance = distance;
                next_waypoint = *waypoint;
                next_idx = idx;
            }
        }

        // Now append the distance optimised waypoint to the new program
        let next_waypoint_count = program_waypoints.get(&next_waypoint).expect("Unpossible state");
        optimised_program.extend(std::iter::repeat_n(next_waypoint, *next_waypoint_count));
        program_waypoints.remove(&next_waypoint);
        idx_current = next_idx;

        // When the program has no unique waypoints left, we're done
        if program_waypoints.is_empty() {
            break;
        }
    }


    optimised_program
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

    #[test]
    fn should_pick_next_furthest_waypoint_when_optimising() {
        assert_eq!(optimise_for_distance(WAYPOINTS, WAYPOINTS), "rvbgyo");
    }

    #[test]
    fn should_optimise_for_distance() {
        let optimised_program = optimise_for_distance(WAYPOINTS, "rybryb");
        let optimised_distance = robot_distance(WAYPOINTS, &optimised_program);
        assert_eq!(optimised_program, "rrbbyy");
        assert_eq!(optimised_distance, 32);

        let optimised_program = optimise_for_distance(WAYPOINTS, "vrvbvg");
        let optimised_distance = robot_distance(WAYPOINTS, &optimised_program);
        assert_eq!(optimised_program, "rvvvbg");
        assert_eq!(optimised_distance, 33);

        let optimised_program = optimise_for_distance(WAYPOINTS, "groovyyoyo");
        let optimised_distance = robot_distance(WAYPOINTS, &optimised_program);
        assert_eq!(optimised_program, "rvgyyyoooo");
        assert_eq!(optimised_distance, 55);

        let optimised_program = optimise_for_distance(WAYPOINTS, "roygbvroygbvroygbv");
        let optimised_distance = robot_distance(WAYPOINTS, &optimised_program);
        assert_eq!(optimised_program, "rrrvvvbbbgggyyyooo");
        assert_eq!(optimised_distance, 103);

    }
}
