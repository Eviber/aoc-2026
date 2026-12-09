pub fn solve(input: &str) -> String {
    let input = input.lines().map(|line| line.split_once(": ").unwrap().1);
    let input: Vec<_> = input.collect();
    let seed: Vec<_> = input[0].chars().collect();
    let pass_start = input[1].parse::<usize>().unwrap() - 1 + 100000000000000;
    let pass_len: usize = input[2].parse().unwrap();
    let mut res = String::with_capacity(pass_len);
    for i in pass_start..(pass_start + pass_len) {
        res.push(char_at_pos(&seed, i));
    }
    res
}

fn char_at_pos(seed: &[char], mut pos: usize) -> char {
    while pos >= seed.len() {
        let (step, step_start) = pos_step(pos, seed.len());
        pos = step - 1 + step - 1 + step_start - pos;
    }
    seed[pos]
}

/// Returns the step that corresponds to the pos and the start of the step
fn pos_step(target: usize, len: usize) -> (usize, usize) {
    let mut pos = len;
    let mut step = 0;
    let mut last_pos = pos;

    while pos <= target {
        last_pos = pos;
        step += 1;
        pos += step;
    }
    (step, last_pos)
}
