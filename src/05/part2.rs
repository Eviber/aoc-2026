use std::collections::{HashSet, VecDeque};

pub fn solve(input: &str) -> usize {
    let mut possible_values: HashSet<usize> = HashSet::new();
    let mut queue: VecDeque<usize> = VecDeque::from([0]);
    let butts: Vec<Button> = input.split_whitespace().map(Button::from).collect();
    while let Some(n) = queue.pop_front() {
        for button in butts.iter() {
            let output = button.press(n);
            if possible_values.contains(&output) {
                continue;
            }
            possible_values.insert(output);
            queue.push_back(output);
        }
    }
    possible_values.into_iter().sum()
}

enum Button {
    Append(usize),
    Multiply(usize),
    Divide(usize),
    Transpose(String, String),
    Octalize,
    Backspace,
}

impl Button {
    fn press(&self, input: usize) -> usize {
        let n = match self {
            Button::Append(n) => input * 10 + n,
            Button::Multiply(n) => input * n,
            Button::Divide(n) => input / n,
            Button::Transpose(a, b) => format!("{input}").replace(a, b).parse().unwrap(),
            Button::Octalize => format!("{input:o}").parse().unwrap(),
            Button::Backspace => input / 10,
        };
        if n >= 10000 {
            input
        } else {
            n
        }
    }
}

impl From<&str> for Button {
    fn from(s: &str) -> Self {
        let s = s.trim().trim_matches(['[', ']']);
        if s.chars().all(|c| c.is_ascii_digit()) {
            Button::Append(s.parse().unwrap())
        } else if let Some(s) = s.strip_prefix('*') {
            Button::Multiply(s.parse().unwrap())
        } else if let Some(s) = s.strip_prefix('/') {
            Button::Divide(s.parse().unwrap())
        } else if let Some((a, b)) = s.split_once("->") {
            Button::Transpose(a.to_string(), b.to_string())
        } else if s == "oct" {
            Button::Octalize
        } else if s == "bksp" {
            Button::Backspace
        } else {
            panic!()
        }
    }
}
