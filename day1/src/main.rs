use std::collections::HashMap;
use std::fs;

fn main() {
    let puzzle = fs::read_to_string("puzzles/day1.txt")
        .expect("Failed to read the puzzle file!");

    let mut a: Vec<(i64, i64)> = puzzle.split_whitespace()
        .map(|sval| sval.parse::<i64>().unwrap())
        .fold(HashMap::new(), |mut m, x| {
            *m.entry(x).or_insert(0) += 1;
            m
        }).into_iter().collect();
    a.sort_by(|p1, p2| p1.1.cmp(&p2.1));

    let result: i64 = a.iter().take(3)
        .map(|(id, _)| *id)
        .product();
    println!("Result: {result}");
}
