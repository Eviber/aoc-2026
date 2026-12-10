// Ok donc, la première idée c'est de faire du backtracking.
// Pas convaincu que ça serait efficace.
//
// Une optimisation serait d'avoir des checks early
// pour déterminer si c'est impossible de tout relier.
//
// Encore mieux serait d'avoir des heuristiques pour pouvoir faire un genre de A*.
//
// Mais ça se trouve rien de tout ça ne fonctionne. Honnêtement j'en sais rien.
// On va voir ce que ça donne.
//
// Une idée d'approche un peu plus intelligente serait de matcher toutes les paires
// d'extrémités ouvertes.

pub fn solve(input: &str) -> usize {
    let mut pcb = Mainboard::new(input);
    pcb.deduce();
    pcb.print();
    let res = pcb.fill();
    assert!(res);
    pcb.print();
    pcb.score()
}

#[derive(Clone)]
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

    fn get(&self, row: isize, col: isize) -> Tile {
        let row = row as usize;
        let col = col as usize;
        *self
            .tiles
            .get(row)
            .and_then(|row| row.get(col))
            .unwrap_or(&Tile::Obstruction)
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

    fn is_valid(&self) -> bool {
        let height = self.tiles.len();
        let width = self.tiles[0].len();
        let mut covered = vec![vec![false; width]; height];
        let mut covered_count = 0;
        for (y, row) in self.tiles.iter().enumerate() {
            for (x, tile) in row.iter().enumerate() {
                if *tile == Tile::Obstruction {
                    covered_count += 1;
                    covered[y][x] = true;
                }
            }
        }
        let mut row = 0;
        let mut col = 0;
        while self.tiles[row][col] == Tile::Obstruction {
            col += 1;
            if col >= width {
                col = 0;
                row += 1;
            }
        }
        let mut next = (row, col);
        loop {
            let (row, col) = next;
            covered_count += 1;
            covered[row][col] = true;
            let tile = self.tiles[row][col];
            next = if tile.must_link_up() && row > 0 && !covered[row - 1][col] {
                (row - 1, col)
            } else if tile.must_link_down() && row < height && !covered[row + 1][col] {
                (row + 1, col)
            } else if tile.must_link_left() && col > 0 && !covered[row][col - 1] {
                (row, col - 1)
            } else if tile.must_link_right() && col < width && !covered[row][col + 1] {
                (row, col + 1)
            } else {
                // loop ended
                return covered_count == width * height;
            }
        }
    }

    fn is_invalid(&self) -> bool {
        let height = self.tiles.len();
        let width = self.tiles[0].len();
        let mut covered = vec![vec![false; width]; height];
        let obstacle_count = self
            .tiles
            .iter()
            .flatten()
            .filter(|tile| **tile == Tile::Obstruction)
            .count();
        for row in 0..height {
            for col in 0..width {
                if covered[row][col]
                    || self.tiles[row][col] == Tile::Damaged
                    || self.tiles[row][col] == Tile::Obstruction
                {
                    continue;
                }
                let mut stack = vec![(row, col)];
                let mut loop_len = 0;
                while let Some((row, col)) = stack.pop() {
                    loop_len += 1;
                    covered[row][col] = true;
                    let tile = self.tiles[row][col];
                    if tile.must_link_up() && row > 0 && !covered[row - 1][col] {
                        stack.push((row - 1, col));
                    }
                    if tile.must_link_down() && row < height && !covered[row + 1][col] {
                        stack.push((row + 1, col));
                    }
                    if tile.must_link_left() && col > 0 && !covered[row][col - 1] {
                        stack.push((row, col - 1));
                    }
                    if tile.must_link_right() && col < width && !covered[row][col + 1] {
                        stack.push((row, col + 1));
                    }
                    if stack.is_empty() {
                        if tile == Tile::Damaged {
                            break;
                        }
                        return loop_len + obstacle_count < width * height;
                    };
                }
            }
        }
        false
    }

    fn possible_traces(&self, row: usize, col: usize) -> Vec<Tile> {
        let width = self.tiles[0].len();
        let height = self.tiles.len();
        let mut res = Vec::from([
            Tile::Vert,
            Tile::Horiz,
            Tile::BelowRight,
            Tile::BelowLeft,
            Tile::TopRight,
            Tile::TopLeft,
        ]);
        if row == 0 || !self.tiles[row - 1][col].can_link_down() {
            res.retain(|tile| !tile.must_link_up());
        }
        if row > 0 && self.tiles[row - 1][col].must_link_down() {
            res.retain(|tile| tile.must_link_up());
        }
        if row >= height - 1 || !self.tiles[row + 1][col].can_link_up() {
            res.retain(|tile| !tile.must_link_down());
        }
        if row < height - 1 && self.tiles[row + 1][col].must_link_up() {
            res.retain(|tile| tile.must_link_down());
        }
        if col == 0 || !self.tiles[row][col - 1].can_link_right() {
            res.retain(|tile| !tile.must_link_left());
        }
        if col > 0 && self.tiles[row][col - 1].must_link_right() {
            res.retain(|tile| tile.must_link_left());
        }
        if col >= width - 1 || !self.tiles[row][col + 1].can_link_left() {
            res.retain(|tile| !tile.must_link_right());
        }
        if col < width - 1 && self.tiles[row][col + 1].must_link_left() {
            res.retain(|tile| tile.must_link_right());
        }
        res
    }

    fn fill(&mut self) -> bool {
        self.deduce();
        if self.is_invalid() {
            return false;
        }
        if self.is_valid() {
            return true;
        }
        for row in 0..self.tiles.len() {
            for col in 0..self.tiles[0].len() {
                if self.tiles[row][col] != Tile::Damaged {
                    continue;
                }
                let traces = self.possible_traces(row, col);
                if traces.len() > 2 {
                    continue;
                }
                for tile in traces {
                    self.tiles[row][col] = tile;
                    let mut dup = self.clone();
                    if dup.fill() {
                        *self = dup;
                        return true;
                    }
                }
                return false;
            }
        }
        self.is_valid()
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

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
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

    fn must_link_down(&self) -> bool {
        matches!(self, Tile::Vert | Tile::BelowRight | Tile::BelowLeft)
    }

    fn must_link_up(&self) -> bool {
        matches!(self, Tile::Vert | Tile::TopRight | Tile::TopLeft)
    }

    fn must_link_left(&self) -> bool {
        matches!(self, Tile::Horiz | Tile::TopLeft | Tile::BelowLeft)
    }

    fn must_link_right(&self) -> bool {
        matches!(self, Tile::Horiz | Tile::TopRight | Tile::BelowRight)
    }

    fn can_link_down(&self) -> bool {
        matches!(
            self,
            Tile::Vert | Tile::BelowRight | Tile::BelowLeft | Tile::Damaged
        )
    }

    fn can_link_up(&self) -> bool {
        matches!(
            self,
            Tile::Vert | Tile::TopRight | Tile::TopLeft | Tile::Damaged
        )
    }

    fn can_link_left(&self) -> bool {
        matches!(
            self,
            Tile::Horiz | Tile::TopLeft | Tile::BelowLeft | Tile::Damaged
        )
    }

    fn can_link_right(&self) -> bool {
        matches!(
            self,
            Tile::Horiz | Tile::TopRight | Tile::BelowRight | Tile::Damaged
        )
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
            Tile::Obstruction => '█',
            Tile::Damaged => '𜸎',
            Tile::Vert => '│',
            Tile::Horiz => '─',
            Tile::BelowRight => '┌',
            Tile::BelowLeft => '┐',
            Tile::TopRight => '└',
            Tile::TopLeft => '┘',
        }
    }
}
