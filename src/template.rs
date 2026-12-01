
const INPUT: &str = include_str!("../inputs/day01.txt");

fn parse(input: &str) -> Vec<i64> {
    input
        .lines()
        .map(|line| line.trim().parse().unwrap())
        .collect()
}

fn part1(input:&str) -> i64 {
    let numbers = parse(input);
    numbers.iter().sum()
}

fn part2(input:&str) -> i64 {
    let numbers = parse(input);
    numbers.iter().filter(|&&n| n > 0).sum()
}

fn main(){
    println!("Part 1: {}", part1(INPUT));
    println!("Part 2: {}", part2(INPUT));
}

#[cfg(test)]
mod tests {
    use super::*;

    // Paste the example from the puzzle text here.
    const EXAMPLE: &str = "\
1
2
-3";

    #[test]
    fn part1_example() {
        assert_eq!(part1(EXAMPLE), 0);
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(EXAMPLE), 3);
    }
}
