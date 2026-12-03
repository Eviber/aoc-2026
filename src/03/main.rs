// fn main() {
//     let input = include_str!("input").trim();
//     let input: Vec<Vec<bool>> = input
//         .lines()
//         .map(|s| s.chars().map(|c| c == '#').collect())
//         .collect();
//     let mut res = 0;
//     for row in 0..(input.len() - 1) {
//         for col in 0..(input[row].len() - 1) {
//             if !input[row][col] {
//                 continue;
//             }
//             for row2 in (row + 1)..input.len() {
//                 let col2 = col + (row2 - row);
//                 if col2 >= input[row2].len() || !input[row2][col2] {
//                     continue;
//                 }
//                 if input[row][col2] && input[row2][col] {
//                     res += 1;
//                 }
//             }
//         }
//     }
//     println!("{res}");
// }

fn main() {
    let input = include_str!("input").trim();
    let input: Vec<Vec<bool>> = input
        .lines()
        .map(|s| s.chars().map(|c| c == '#').collect())
        .collect();
    let mut res = 0;
    for row in 0..(input.len() - 1) {
        for col in 0..(input[row].len() - 1) {
            if !input[row][col] {
                continue;
            }
            for row2 in row..input.len() {
                for col2 in (col + 1)..input[row2].len() {
                    if !input[row2][col2] {
                        continue;
                    }
                    // on est sur un point à droite et au moins sur la même ligne que l'origine
                    // si en transposant le delta depuis l'origine sur ce point, et sur le point
                    // résultant, on a des points, c'est un carré valide.
                    let drow = row2 - row;
                    let dcol = col2 - col;
                    let row3 = row2 + dcol;
                    let col3 = col2.wrapping_sub(drow);
                    if row3 >= input.len() || col3 >= input[row3].len() || !input[row3][col3] {
                        continue;
                    }
                    let row4 = row3.wrapping_sub(drow);
                    let col4 = col3.wrapping_sub(dcol);
                    if row4 >= input.len() || col4 >= input[row4].len() || !input[row4][col4] {
                        continue;
                    }
                    res += 1;
                }
            }
        }
    }
    println!("{res}");
}
