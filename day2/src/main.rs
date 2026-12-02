use std::collections::HashMap;
use std::fs;

type DistanceMatrix = HashMap<char, HashMap<char, i32>>;

fn build_distance_matrix(pattern: &str) -> DistanceMatrix {
    let p_vec: Vec<char> = pattern.chars().collect();
    let len = p_vec.len();
    let mut matrix: HashMap<char, HashMap<char, i32>> = HashMap::new();
    for (i, ch) in pattern.trim().chars().enumerate() {
        for step in 1..=len {
            matrix.entry(ch).or_default()
                .insert(p_vec[(i + step) % len], step as i32);
        }
    }
    matrix
}

fn travel(distance_matrix: &DistanceMatrix, puzzle: &str) -> i32 {
    let mut distance: i32 = 0;
    let mut current_waypoint = 'r';
    for ch in puzzle.trim().chars() {
        distance += distance_matrix[&current_waypoint][&ch];
        current_waypoint = ch;
    }
    distance
}

fn rearrange_and_travel(distance_matrix: &DistanceMatrix, puzzle: &str) -> i32 {
    let mut distance = 0;
    let mut occurrences = puzzle.trim().chars()
        .fold(HashMap::new(), |mut m, x| {
            *m.entry(x).or_insert(0) += 1;
            m
        });
    let mut current_waypoint = 'r';
    while !occurrences.is_empty() {
        let (&ch, &dist) = distance_matrix[&current_waypoint].iter()
            .filter(|(ch, _)| occurrences.contains_key(ch))
            .max_by_key(|(_, val)| **val)
            .unwrap();
        distance += (occurrences.remove(&ch).unwrap() - 1) * 6 + dist;
        current_waypoint = ch;
    }
    distance
}

fn main() {
    let puzzle = fs::read_to_string("puzzles/day2.txt").unwrap();
    let pattern_matrix = build_distance_matrix("roygbv");
    println!("Puzzle one solution: {:?}", travel(&pattern_matrix, &puzzle));
    println!("Puzzle two solution: {:?}", rearrange_and_travel(&pattern_matrix, &puzzle));
}
