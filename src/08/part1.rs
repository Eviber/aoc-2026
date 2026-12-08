pub fn solve(input: &str) -> String {
    let input = input.lines().map(|line| line.split_once(": ").unwrap().1);
    let input: Vec<_> = input.collect();
    let mut s = input[0].to_string();
    let pass_start = input[1].parse::<usize>().unwrap() - 1;
    let pass_len: usize = input[2].parse().unwrap();
    let mut cursor = 0;
    let mut step = 1;
    while s.len() <= pass_start + pass_len {
        let slice = &s[cursor..(cursor + step)];
        let slice: String = slice.chars().rev().collect();
        s.push_str(&slice);
        cursor += 1;
        step += 1;
    }
    s[pass_start..(pass_start + pass_len)].to_string()
}
