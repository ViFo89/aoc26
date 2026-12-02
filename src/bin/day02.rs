use std::str::Chars;  

const INPUT: &str = include_str!("../inputs/day02.txt");

const WAYPOINTS: &[u8; 6] = b"roygbv";
const WAYPOINTS_LEN: usize = WAYPOINTS.len();


fn dist(pos: &[usize; 256], from:u8, to: u8) -> usize {
    let d = (pos[to as usize] + WAYPOINTS_LEN - pos[from as usize]) % WAYPOINTS_LEN;
    if d == 0 { WAYPOINTS_LEN } else { d }
}

fn part1(input:&str) -> usize {
    let mut pos = [0usize; 256];
    for (i, &c) in WAYPOINTS.iter().enumerate() {
        pos[c as usize] = i;
    }

    let mut current = b'r';
    let mut total = 0;
    for b in input.trim().bytes() {
        total += dist(&pos, current, b);
        current = b;
    }

    total
}

fn count_occurrences(input: &str) -> [usize; 256] {
    let mut counts = [0usize; 256];
    for c in input.chars() {
        counts[c as usize] += 1;
    }
    counts
}

fn part2(input:&str) -> usize {
    let counts = count_occurrences(input);
    let mut order = String::new();

    // `r` first, then backwards round the ring, so every move is as long as possible.
    for &wp in b"rvbgyo" {
        for _ in 0..counts[wp as usize] {
            order.push(wp as char);
        }
    }
    part1(&order)
}

fn main(){
    aoc26::run("Part 1", INPUT, part1);
    aoc26::run("Part 2", INPUT, part2);
}

#[cfg(test)]
mod tests {
    use super::*;

    // Paste the example from the puzzle text here.
    const EXAMPLE_1: &str = "roygbv";
    const EXAMPLE_2: &str = "vbgyor"; 
    const EXAMPLE_3: &str = "vvvvvv"; 

    #[test]
    fn part1_example_1() {
        assert_eq!(part1(EXAMPLE_1), 11);
    }
    #[test]
    fn part1_example_2() {
        assert_eq!(part1(EXAMPLE_2), 30);
    }
    #[test]
    fn part1_example_3() {
        assert_eq!(part1(EXAMPLE_3), 35);
    }

    #[test]
    fn part2_example_1() {
        assert_eq!(part2("vrvbvg"), 33);
    }

    #[test]
    fn part2_example_2() {
        assert_eq!(part2("groovyyoyo"), 55);
    }

    #[test]
    fn part2_example_3() {
        assert_eq!(part2("roygbvroygbvroygbv"), 103);
    }
}
