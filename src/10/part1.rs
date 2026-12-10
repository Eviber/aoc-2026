use std::collections::{HashSet, VecDeque};

pub fn solve(input: &str) -> usize {
    input
        .split("\n\n")
        .map(|s| Region::new(s).total_shelter_dist())
        .product()
}

struct Region {
    map: Vec<Vec<Tile>>,
    robots: Vec<Pos>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Tile {
    Wall,
    Empty,
    Shelter,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
struct Pos {
    x: usize,
    y: usize,
}

impl Region {
    fn new(s: &str) -> Region {
        let s = s.trim();
        let mut map = Vec::new();
        let mut robots = Vec::new();
        for (y, line) in s.lines().enumerate() {
            let mut row = Vec::new();
            for (x, c) in line.chars().enumerate() {
                if c == '@' {
                    robots.push(Pos { x, y });
                }
                row.push(c.into());
            }
            map.push(row);
        }
        Region { map, robots }
    }

    #[allow(dead_code)]
    fn print(&self) {
        for (y, row) in self.map.iter().enumerate() {
            for (x, tile) in row.iter().enumerate() {
                let c = if self.robots.contains(&Pos { x, y }) {
                    '@'
                } else {
                    char::from(tile)
                };
                print!("{}", c);
            }
            println!();
        }
    }

    fn shelter_dist(&self, pos: Pos) -> usize {
        let mut visited = HashSet::new();
        let mut queue = VecDeque::new();
        queue.push_back((0, pos));
        while let Some((dist, pos)) = queue.pop_front() {
            if self[pos] == Tile::Shelter {
                return dist;
            }
            if visited.contains(&pos) || self[pos] == Tile::Wall {
                continue;
            }
            visited.insert(pos);
            queue.push_back((
                dist + 1,
                Pos {
                    x: pos.x - 1,
                    y: pos.y,
                },
            ));
            queue.push_back((
                dist + 1,
                Pos {
                    x: pos.x + 1,
                    y: pos.y,
                },
            ));
            queue.push_back((
                dist + 1,
                Pos {
                    x: pos.x,
                    y: pos.y - 1,
                },
            ));
            queue.push_back((
                dist + 1,
                Pos {
                    x: pos.x,
                    y: pos.y + 1,
                },
            ));
        }
        unreachable!()
    }

    fn total_shelter_dist(&self) -> usize {
        self.robots.iter().map(|pos| self.shelter_dist(*pos)).sum()
    }
}

impl From<char> for Tile {
    fn from(c: char) -> Self {
        match c {
            '#' => Tile::Wall,
            '.' => Tile::Empty,
            '@' => Tile::Empty,
            'S' => Tile::Shelter,
            _ => panic!(),
        }
    }
}

impl From<&Tile> for char {
    fn from(tile: &Tile) -> Self {
        match tile {
            Tile::Wall => '#',
            Tile::Empty => '.',
            Tile::Shelter => 'S',
        }
    }
}

impl std::ops::Index<Pos> for Region {
    type Output = Tile;

    fn index(&self, pos: Pos) -> &Self::Output {
        &self.map[pos.y][pos.x]
    }
}
