// This year I will be solving the Advent of Code in JS and Rust.
// JS solution will not use AI while Rust solution will be AI-assisted.

/**
  Prompts:
 
  Part 1:
  Advent of code 2026 day 1 is live. https://adventofcode.com/2026/day/1
  For first part I need to sort the given intergers in input file in decending order and multiply the 3 most common integers. Write a program in rust for this. Follow directory st.

  Part 2:
  For the second part, i need to multiply 3 least common ids. Append the logic in same file.
 
*/

use std::collections::HashMap;
use std::io::{self, Read};

fn main() {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).unwrap();

    let mut counts: HashMap<i64, usize> = HashMap::new();
    for line in input.lines().filter(|l| !l.is_empty()) {
        let id: i64 = line.trim().parse().unwrap();
        *counts.entry(id).or_insert(0) += 1;
    }

    let mut freq: Vec<(i64, usize)> = counts.into_iter().collect();
    freq.sort_by(|a, b| b.1.cmp(&a.1));

    // Part 1: product of 3 most common IDs
    let result: i64 = freq.iter().take(3).map(|(id, _)| id).product();
    println!("{}", result);

    // Part 2: product of 3 least common IDs
    let result2: i64 = freq.iter().rev().take(3).map(|(id, _)| id).product();
    println!("{}", result2);
}
