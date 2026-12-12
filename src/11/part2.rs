type IdRange = (i64, i64);

pub fn solve(input: &str) -> i64 {
    let mut values: Vec<IdRange> = vec![(2026, 2026)];
    for line in input.lines().rev() {
        values = get_valid_inputs(line, values);
    }
    values.into_iter().map(|(start, end)| end - start + 1).sum()
}

fn get_valid_inputs(instruction: &str, outputs: Vec<IdRange>) -> Vec<IdRange> {
    let instruction = instruction.trim_prefix("acc = ");
    if let Some((operation, condition)) = instruction.split_once(" if ") {
        let tokens: Vec<&str> = condition.split_whitespace().collect();
        let n: i64 = tokens[2].parse().unwrap();
        let op = tokens[1];
        let (_, excluded_ranges) = split_ranges(op, n, outputs.clone());
        let (operation, mut inputs, mut excluded_ranges) = (operation, outputs, excluded_ranges);
        op_on_ranges(operation, &mut inputs);
        let (mut trimmed_inputs, _) = split_ranges(op, n, inputs.clone());
        trimmed_inputs.append(&mut excluded_ranges);
        merge_ranges(trimmed_inputs)
    } else {
        let (operation, mut inputs, mut excluded_ranges) = (instruction, outputs, Vec::new());
        op_on_ranges(operation, &mut inputs);
        inputs.append(&mut excluded_ranges);
        merge_ranges(inputs)
    }
}

fn split_ranges(op: &str, n: i64, mut ranges: Vec<IdRange>) -> (Vec<IdRange>, Vec<IdRange>) {
    let mut included_ranges = Vec::new();
    let mut excluded_ranges = Vec::new();
    let less = op == "<";
    ranges = merge_ranges(ranges);
    for range in ranges {
        if less {
            if range.1 < n {
                included_ranges.push(range);
            } else if range.0 < n {
                included_ranges.push((range.0, n-1));
                excluded_ranges.push((n, range.1));
            } else {
                excluded_ranges.push(range);
            }
        } else {
            if range.0 > n {
                included_ranges.push(range);
            } else if range.1 > n {
                excluded_ranges.push((range.0, n));
                included_ranges.push((n+1, range.1));
            } else {
                excluded_ranges.push(range);
            }
        }
    }
    (included_ranges, excluded_ranges)
}

fn merge_ranges(mut ranges: Vec<IdRange>) -> Vec<IdRange> {
    ranges.sort_by_key(|r| r.0);
    let mut merged = vec![ranges[0]];
    for range in ranges.into_iter().skip(1) {
        let last = merged.len() - 1;
        if merged[last].1 + 1 >= range.0 {
            assert!(merged[last].1 <= range.1);
            merged[last].1 = range.1;
        } else {
            merged.push(range);
        }
    }
    merged
}

fn op_on_ranges(operation: &str, ranges: &mut [IdRange]) {
    let tokens: Vec<_> = operation.split_whitespace().collect();
    let a = tokens[0];
    let op = tokens[1];
    let b = tokens[2];

    let mut n: i64 = if a == "acc" {
        b.parse().unwrap()
    } else {
        a.parse().unwrap()
    };
    if op == "+" {
        n = -n;
    }
    if op == "-" && b == "acc" {
        invert_ranges(ranges);
    }
    add_to_ranges(ranges, n);
}

fn invert_ranges(ranges: &mut [IdRange]) {
    for range in ranges {
        let max = -range.0;
        let min = -range.1;
        range.0 = min;
        range.1 = max;
    }
}

fn add_to_ranges(ranges: &mut [IdRange], n: i64) {
    for range in ranges {
        range.0 += n;
        range.1 += n;
    }
}
