use std::collections::HashMap;

pub fn solve(input: &str) -> String {
    let mut loc_map = HashMap::new();
    for line in input.lines() {
        let (name, rest) = line.split_once(" is ").unwrap();
        let loc = Location::from(rest);
        loc_map.insert(name.to_string(), loc);
    }
    let Pos { x, y } = compute_loc(&mut loc_map, "SHOVEL".to_string());
    format!("{x},{y}")
}

#[derive(Debug, Clone)]
enum Location {
    Pos(Pos),
    Delta(Pos, String),
    Between(String, String),
}

#[derive(Debug, Clone, Copy)]
struct Pos {
    x: i32,
    y: i32,
}

fn compute_loc(loc_map: &mut HashMap<String, Location>, loc_id: String) -> Pos {
    let loc = loc_map.get(&loc_id).unwrap().clone();
    let pos = match loc {
        Location::Pos(pos) => pos,
        Location::Delta(pos, anchor) => compute_loc(loc_map, anchor) + pos,
        Location::Between(a, b) => {
            let a = compute_loc(loc_map, a);
            let b = compute_loc(loc_map, b);
            (b - a) / 2 + a
        }
    };
    loc_map.insert(loc_id, Location::Pos(pos));
    pos
}

impl<'a> From<&'a str> for Location {
    fn from(s: &'a str) -> Self {
        if let Some(s) = s.strip_prefix("at ") {
            Location::Pos(s.into())
        } else if let Some(s) = s.strip_prefix("between ") {
            let (a, b) = s.split_once(" and ").unwrap();
            Location::Between(a.to_string(), b.to_string())
        } else {
            let (s, anchor) = s.split_once(" from ").unwrap();
            Location::Delta(s.into(), anchor.to_string())
        }
    }
}

impl From<&str> for Pos {
    fn from(s: &str) -> Self {
        let (x, y) = s.split_once(",").unwrap();
        let x = x.parse().unwrap();
        let y = y.parse().unwrap();
        Pos { x, y }
    }
}

impl std::ops::Add for Pos {
    type Output = Pos;

    fn add(mut self, rhs: Self) -> Self::Output {
        self.x += rhs.x;
        self.y += rhs.y;
        self
    }
}

impl std::ops::Sub for Pos {
    type Output = Pos;

    fn sub(mut self, rhs: Self) -> Self::Output {
        self.x -= rhs.x;
        self.y -= rhs.y;
        self
    }
}

impl std::ops::Div<i32> for Pos {
    type Output = Pos;

    fn div(mut self, rhs: i32) -> Self::Output {
        self.x /= rhs;
        self.y /= rhs;
        self
    }
}
