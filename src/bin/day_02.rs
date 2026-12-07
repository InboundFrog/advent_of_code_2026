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
    reader
        .read_line(&mut program)
        .expect("Unable to read input program");
    let program = program.trim();

    let distance = robot_distance(WAYPOINTS, program);
    println!("Distance: {}", distance);
    let optimised_program = optimise_for_distance(WAYPOINTS, program);
    let distance = robot_distance(WAYPOINTS, &optimised_program);
    println!("Optimised Distance: {}", distance);
    println!("Optimised Program: {}", optimised_program);
}

fn optimise_for_distance(waypoints_pattern: &str, program: &str) -> String {
    // The longest distance we can travel is from the same waypoint to the same waypoint.
    // So we want to string together _all_ the same waypoints. e.g. all r's, followed by all
    // v's, etc.
    // This means the optimization problem breaks down to the optimal order for a single set of
    // waypoints (e.g. only one of each).
    // If the first waypoint is our starting waypoint, that always needs to be our first optimal
    // waypoint.
    // Following that, we want the most distance from that first waypoint, which is the _last_
    // waypoint.
    // Following that, we need to wrap around to each waypoint before the last.
    // e.g. for roygbv
    //   r is the first optimal waypoint to use for distance (6 from next r)
    //   v is the _next_ optimal waypoint to use for distance (5 from r)
    //   b is the _next_ optimal waypoint to use for distance (5 from v)
    //   g is the _next_ optimal waypoint to use for distance (5 from b)
    //   y is the _next_ optimal waypoint to use for distance (5 from g)
    //   o is the _next_ optimal waypoint to use for distance (5 from y)
    // Which leaves us with a constant map of the optimal waypoint selection: rvbgyo
    // So our optimal pattern will always be:
    //   waypoints[0] + rev(waypoints[1..waypoint.len()])
    // This makes it a sorting problem, where we want to change the waypoint ordering as follows:
    //   waypoint_idx(...) waypoint distance_order_idx(...)
    //   ----------------- -------- -----------------------
    //                   0        r                       0
    //                   1        o                       5
    //                   2        y                       4
    //                   3        g                       3
    //                   4        b                       2
    //                   5        v                       1
    //
    // This breaks down neatly as: distance_order_idx = (waypoints.len() - waypoint_idx) % waypoints.len()
    //
    let waypoint_count = waypoints_pattern.len();
    let mut program_waypoints: Vec<char> = program.chars().collect();
    program_waypoints
        .sort_by_key(|c| (waypoint_count - waypoint_idx(waypoints_pattern, *c)) % waypoint_count);

    program_waypoints.iter().collect()
}

fn robot_distance(waypoints_pattern: &str, program: &str) -> usize {
    let waypoint_count = waypoints_pattern.len();
    let mut distance = 0;
    let mut current_idx = 0;

    for waypoint in program.chars() {
        let next_idx = waypoint_idx(waypoints_pattern, waypoint);
        distance += waypoint_distance(waypoint_count, current_idx, next_idx);
        current_idx = next_idx;
    }

    distance
}

#[inline]
fn waypoint_idx(waypoints_pattern: &str, waypoint: char) -> usize {
    waypoints_pattern
        .find(waypoint)
        .expect("Program contains invalid waypoint")
}

#[inline]
fn waypoint_distance(waypoints_total: usize, idx_current: usize, idx_next: usize) -> usize {
    (idx_next + waypoints_total - idx_current - 1) % waypoints_total + 1
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn should_respect_the_passed_waypoint_pattern_when_calculating_distance() {
        // Older code hardcoded the use of WAYPOINTS when calculating the robot distance, so we
        // add a test with a custom pattern to ensure the custom pattern is being used.
        assert_eq!(robot_distance("012345", "0"), 6);
    }

    #[test]
    fn should_respect_the_passed_waypoint_pattern_when_optimising_programs() {
        // Older code hardcoded the use of WAYPOINTS when calculating the robot distance, so we
        // add a test with a custom pattern to ensure the custom pattern is being used so we don't
        // make the same mistake in distance optimization.
        assert_eq!(optimise_for_distance("asdfgh", "asdfgh"), "ahgfds");
    }

    #[test]
    fn should_return_zero_for_empty_program() {
        assert_eq!(robot_distance(WAYPOINTS, ""), 0);
    }

    #[test]
    fn should_return_empty_program_for_distance_optimized_empty_program() {
        assert_eq!(optimise_for_distance(WAYPOINTS, ""), "");
    }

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
    fn should_pick_next_furthest_waypoint_when_optimising_for_distance() {
        assert_eq!(optimise_for_distance(WAYPOINTS, WAYPOINTS), "rvbgyo");
        // A numeric example, to make it clear what the sorting order becomes for optimal distance
        // programs
        assert_eq!(optimise_for_distance("012345", "012345"), "054321");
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
