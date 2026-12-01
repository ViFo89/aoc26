use std::collections::HashMap;
use std::cmp::Reverse;

const INPUT: &str = include_str!("../inputs/day01.txt");

fn parse(input: &str) -> Vec<i64> {
    input
        .lines()
        .map(|line| line.trim().parse().unwrap())
        .collect()
}

fn part1(input:&str) -> i64 {
    let mut count_map  : HashMap<i64, i64> = HashMap::new();
    let numbers = parse(input);
    for &n in &numbers {
        *count_map.entry(n).or_insert(0) += 1;
    }
    let mut pairs: Vec<(i64, i64)> = count_map.into_iter().collect();
    pairs.sort_by_key(|&(_, c)| Reverse(c));

    pairs.iter().take(3).map(|&(n,_)| n).product()
}

fn part2(input:&str) -> i64 {
    let mut count_map  : HashMap<i64, i64> = HashMap::new();
    let numbers = parse(input);
    for &n in &numbers {
        *count_map.entry(n).or_insert(0) += 1;
    }
    let mut pairs: Vec<(i64, i64)> = count_map.into_iter().collect();
    pairs.sort_by_key(|&(_, c)| c);

    pairs.iter().take(3).map(|&(n,_)| n).product()
}

fn main(){
    println!("Part 1: {}", part1(INPUT));
    println!("Part 2: {}", part2(INPUT));
}

#[cfg(test)]
mod tests {
    use super::*;

    // Paste the example from the puzzle text here.
    const TEST_INPUT: &str = "\
57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76";

    #[test]
    fn part1_example() {
        assert_eq!(part1(TEST_INPUT), 186276);
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(TEST_INPUT), 193050);
    }
}
