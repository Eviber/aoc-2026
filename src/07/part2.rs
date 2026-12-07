use std::collections::HashMap;

pub fn solve(input: &str) -> String {
    let mut ruleset = Rules::parse(input);
    for (name, locs) in &ruleset.points {
        println!("{name}");
        for loc in locs {
            println!("  {loc:?}");
        }
    }
    let Pos { x, y } = compute_loc(&mut ruleset, "SHOVEL".to_string());
    // let (x, y) = (0, 0);
    format!("{x},{y}")
}

struct Rules {
    points: HashMap<String, Vec<Rule>>,
    rules: HashMap<Rule, Vec<String>>,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
enum Rule {
    Pos(Pos),
    Delta(String, Pos, String),
    Between(String, String, String),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct Pos {
    x: i32,
    y: i32,
}

// On va ignorer les déductions de type between quand c'est pas le milieu qui est inconnu
//
// Première étape : merge les points qui sont au même endroit
//
// on oublie
//
// 1 : faire un graph de toute les règles
//
// map id -> [edges]
// map edge -> [id]
//
// En partant de a
//
// Pour chaque edge a-b
//   trouver tout les edges équivalents
//   ex :
//      - a -> b == c -> b ===> a == c
//      - a -> b == a -> c ===> b == c
//      - a <> b <> c == a <> x <> c | a <> b <> x | x <> b <> c ===> x == (b|c|a)
//
//  les fusionner (aka draw the rest of the fucking owl)

fn compute_loc(ruleset: &mut Rules, loc_id: String) -> Pos {
    let rules = ruleset.points.get(&loc_id).unwrap().clone();
    for rule in &rules {
        ruleset.merge(rule);
    }
    todo!();
}

// let pos = match rule {
//     Rule::Pos(pos) => pos,
//     Rule::Delta(a, pos, b) => compute_loc(ruleset, b) + pos,
//     Rule::Between(a, b, c) => {
//         let a = compute_loc(ruleset, a);
//         let b = compute_loc(ruleset, b);
//         (b - a) / 2 + a
//     }
// };

impl Rules {
    fn parse(input: &str) -> Self {
        let mut points = HashMap::new();
        let mut rules = HashMap::new();
        for line in input.lines() {
            let (names, loc) = Rule::parse(line);
            for name in names {
                points
                    .entry(name.clone())
                    .or_insert_with(Vec::new)
                    .push(loc.clone());
                rules.entry(loc.clone()).or_insert_with(Vec::new).push(name);
            }
        }
        Rules { points, rules }
    }

    fn merge(&mut self, rule: &Rule) {
        let eq_rules: Vec<_> = self
            .rules
            .keys()
            .filter(|other| rule.is_equivalent_to(other))
            .cloned()
            .collect();
        for rule in eq_rules {
            todo!("{:?}", rule);
        }
    }
}

impl Rule {
    fn parse(input: &str) -> (Vec<String>, Self) {
        let (name, input) = input.split_once(" is ").unwrap();
        if let Some(s) = input.strip_prefix("at ") {
            (vec![name.to_string()], Rule::Pos(s.into()))
        } else if let Some(s) = input.strip_prefix("between ") {
            let (a, b) = s.split_once(" and ").unwrap();
            let (a, b) = if a < b { (a, b) } else { (b, a) };
            let loc = Rule::Between(a.to_string(), name.to_string(), b.to_string());
            (vec![name.to_string()], loc.clone())
        } else {
            let (dist, anchor) = input.split_once(" from ").unwrap();
            let dist: Pos = dist.into();
            let invert = -dist;
            let mut names = vec![name.to_string(), anchor.to_string()];
            names.sort_unstable();
            if name < anchor {
                (
                    names,
                    Rule::Delta(name.to_string(), dist, anchor.to_string()),
                )
            } else {
                (
                    names,
                    Rule::Delta(anchor.to_string(), invert, name.to_string()),
                )
            }
        }
    }

    fn is_equivalent_to(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Pos(a), Self::Pos(b)) => a == b,
            (Self::Delta(a1, delta_1, b1), Self::Delta(a2, delta_2, b2)) => {
                let delta_1 = *delta_1;
                let delta_2 = *delta_2;
                if delta_1 == delta_2 {
                    a1 == a2 || b1 == b2
                } else if delta_1 == -delta_2 {
                    a1 == b2 || b1 == a2
                } else {
                    false
                }
            }
            (Self::Between(a1, b1, c1), Self::Between(a2, b2, c2)) => {
                let a = a1 == a2;
                let b = b1 == b2;
                let c = c1 == c2;
                (a && b) || (b && c) || (a && c)
            }
            _ => false,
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

impl std::ops::Neg for Pos {
    type Output = Self;

    fn neg(self) -> Self::Output {
        Pos {
            x: -self.x,
            y: -self.y,
        }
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
