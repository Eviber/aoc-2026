mod part1;
mod part2;

fn main() {
    let input = include_str!("input").trim();
    println!("Part 1: {}", part1::solve(input));
    println!();
    println!("Part 2: {}", part2::solve(input));
}
