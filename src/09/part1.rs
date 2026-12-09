pub fn solve(input: &str) -> usize {
    let mut pcb = Mainboard::new(input);
    pcb.print();
    pcb.deduce();
    pcb.print();
    pcb.score()
}

struct Mainboard {
    tiles: Vec<Vec<Tile>>,
}

impl Mainboard {
    fn new(input: &str) -> Self {
        Mainboard {
            tiles: input
                .lines()
                .map(|line| line.chars().map(Tile::from).collect::<Vec<Tile>>())
                .collect(),
        }
    }

    fn score(&self) -> usize {
        self.tiles
            .iter()
            .enumerate()
            .flat_map(|(y, row)| {
                row.iter()
                    .map(Tile::score)
                    .enumerate()
                    .map(move |(x, score)| score * (1 + y + 1000 * x))
            })
            .sum()
    }

    fn deduce(&mut self) {
        let mut changed = true;

        while changed {
            changed = false;
            for row in 0..self.tiles.len() {
                for col in 0..self.tiles[row].len() {
                    if self.tiles[row][col] != Tile::Damaged {
                        continue;
                    }
                    let mut top = row > 0
                        && matches!(
                            self.tiles[row - 1][col],
                            Tile::Vert | Tile::BelowRight | Tile::BelowLeft
                        );
                    let mut bottom = row + 1 < self.tiles.len()
                        && matches!(
                            self.tiles[row + 1][col],
                            Tile::Vert | Tile::TopRight | Tile::TopLeft
                        );
                    let mut left = col > 0
                        && matches!(
                            self.tiles[row][col - 1],
                            Tile::Horiz | Tile::TopRight | Tile::BelowRight
                        );
                    let mut right = col + 1 < self.tiles[row].len()
                        && matches!(
                            self.tiles[row][col + 1],
                            Tile::Horiz | Tile::TopLeft | Tile::BelowLeft
                        );
                    let mut count = top as u8 + bottom as u8 + left as u8 + right as u8;

                    if count != 2 {
                        top = row > 0
                            && matches!(
                                self.tiles[row - 1][col],
                                Tile::Damaged | Tile::Vert | Tile::BelowRight | Tile::BelowLeft
                            );
                        bottom = row + 1 < self.tiles.len()
                            && matches!(
                                self.tiles[row + 1][col],
                                Tile::Damaged | Tile::Vert | Tile::TopRight | Tile::TopLeft
                            );
                        left = col > 0
                            && matches!(
                                self.tiles[row][col - 1],
                                Tile::Damaged | Tile::Horiz | Tile::TopRight | Tile::BelowRight
                            );
                        right = col + 1 < self.tiles[row].len()
                            && matches!(
                                self.tiles[row][col + 1],
                                Tile::Damaged | Tile::Horiz | Tile::TopLeft | Tile::BelowLeft
                            );
                        count = top as u8 + bottom as u8 + left as u8 + right as u8;
                    }
                    if count != 2 {
                        continue;
                    }
                    self.tiles[row][col] = if top && bottom {
                        Tile::Vert
                    } else if left && right {
                        Tile::Horiz
                    } else if top && left {
                        Tile::TopLeft
                    } else if top && right {
                        Tile::TopRight
                    } else if bottom && left {
                        Tile::BelowLeft
                    } else if bottom && right {
                        Tile::BelowRight
                    } else {
                        unreachable!();
                    };
                    changed = true;
                }
            }
        }
    }

    fn print(&self) {
        for row in &self.tiles {
            for tile in row {
                print!("{}", char::from(tile));
            }
            println!();
        }
        println!();
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Tile {
    Obstruction,
    Damaged,
    Vert,
    Horiz,
    BelowRight,
    BelowLeft,
    TopRight,
    TopLeft,
}

impl Tile {
    fn score(&self) -> usize {
        match self {
            Tile::Obstruction => 0,
            Tile::Damaged => 0,
            Tile::Vert => 2,
            Tile::Horiz => 3,
            Tile::BelowRight => 5,
            Tile::BelowLeft => 7,
            Tile::TopRight => 11,
            Tile::TopLeft => 13,
        }
    }
}

impl From<char> for Tile {
    fn from(value: char) -> Self {
        match value {
            '#' => Tile::Obstruction,
            '.' => Tile::Damaged,
            '|' => Tile::Vert,
            '-' => Tile::Horiz,
            'F' => Tile::BelowRight,
            '7' => Tile::BelowLeft,
            'L' => Tile::TopRight,
            'J' => Tile::TopLeft,
            _ => panic!(),
        }
    }
}

impl From<&Tile> for char {
    fn from(value: &Tile) -> Self {
        match value {
            Tile::Obstruction => '#',
            Tile::Damaged => '.',
            Tile::Vert => '|',
            Tile::Horiz => '-',
            Tile::BelowRight => 'F',
            Tile::BelowLeft => '7',
            Tile::TopRight => 'L',
            Tile::TopLeft => 'J',
        }
    }
}
