pub fn solve(input: &str) -> i64 {
    let mut acc = 2026;
    for line in input.lines() {
        let line = line.trim_prefix("acc = ");
        let operation = if let Some((operation, condition)) = line.split_once(" if ") {
            let tokens: Vec<&str> = condition.split_whitespace().collect();
            assert_eq!(tokens[0], "acc");
            let n: i64 = tokens[2].parse().unwrap();
            let op = tokens[1];
            if op == "<" {
                if acc >= n {
                    continue;
                }
            } else if op == ">" {
                if acc <= n {
                    continue;
                }
            } else {
                unreachable!();
            }
            operation
        } else {
            line
        };
        let tokens: Vec<_> = operation.split_whitespace().collect();
        let a = tokens[0];
        let op = tokens[1];
        let b = tokens[2];
        let a = if a == "acc" { acc } else { a.parse().unwrap() };
        let b = if b == "acc" { acc } else { b.parse().unwrap() };
        acc = match op {
            "-" => a - b,
            "+" => a + b,
            _ => unreachable!(),
        };
    }
    acc
}
