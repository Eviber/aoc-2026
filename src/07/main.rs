mod part1;

fn main() {
    let input = include_str!("input").trim();
    println!("Part 1: {}", part1::solve(input));
}
