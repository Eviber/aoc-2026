use itertools::Itertools;
use std::collections::HashSet;

pub fn solve(input: &str) -> usize {
    println!("{input}");
    let mut possible_values: HashSet<usize> = HashSet::new();
    let mut mc = Microwave::new(input);
    let combs = itertools::repeat_n(0..mc.butts.len(), 3).multi_cartesian_product();
    for comb in combs {
        mc.value = 0;
        for i in comb {
            mc.press(i);
        }
        possible_values.insert(mc.value);
    }
    possible_values.into_iter().sum()
}

/// The *fancy* kind
struct Microwave {
    value: usize,
    butts: Vec<Button>,
}

enum Button {
    Append(usize),
    Multiply(usize),
    Divide(usize),
    Transpose(String, String),
    Octalize,
    Backspace,
}

impl Microwave {
    fn new(s: &str) -> Self {
        let butts = s.split_whitespace().map(Button::from).collect();
        Microwave { value: 0, butts }
    }

    fn press(&mut self, idx: usize) {
        self.value = self.butts[idx].press(self.value);
    }
}

impl Button {
    fn press(&self, input: usize) -> usize {
        match self {
            Button::Append(n) => input * 10 + n,
            Button::Multiply(n) => input * n,
            Button::Divide(n) => input / n,
            Button::Transpose(a, b) => format!("{input}").replace(a, b).parse().unwrap(),
            Button::Octalize => format!("{input:o}").parse().unwrap(),
            Button::Backspace => input / 10,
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
