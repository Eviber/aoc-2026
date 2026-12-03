pub fn solve(input: &str) -> u64 {
    let input: Vec<Vec<bool>> = input
        .lines()
        .map(|s| s.chars().map(|c| c == '#').collect())
        .collect();
    let mut res = 0;
    for row in 0..(input.len() - 1) {
        for col in 0..(input[row].len() - 1) {
            if !input[row][col] {
                continue;
            }
            for row2 in (row + 1)..input.len() {
                let col2 = col + (row2 - row);
                if col2 >= input[row2].len() || !input[row2][col2] {
                    continue;
                }
                if input[row][col2] && input[row2][col] {
                    res += 1;
                }
            }
        }
    }
    res
}
