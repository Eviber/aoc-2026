// fn main() {
//     let input = include_str!("input").trim();
//     let waypoints = ['r', 'o', 'y', 'g', 'b', 'v'];
//     let mut pos = 0;
//     let mut length_travelled = 0;
//     for c in input.chars() {
//         length_travelled += 1;
//         pos = (pos + 1) % waypoints.len();
//         while waypoints[pos] != c {
//             pos = (pos + 1) % waypoints.len();
//             length_travelled += 1;
//         }
//     }
//     println!("{length_travelled}");
// }

fn main() {
    let input = include_str!("input").trim();
    let waypoints = ['r', 'o', 'y', 'g', 'b', 'v'];
    let mut rearranged_input = String::with_capacity(input.len());
    for _ in 0..input.chars().filter(|c| *c == 'r').count() {
        rearranged_input.push('r');
    }
    for _ in 0..input.chars().filter(|c| *c == 'v').count() {
        rearranged_input.push('v');
    }
    for _ in 0..input.chars().filter(|c| *c == 'b').count() {
        rearranged_input.push('b');
    }
    for _ in 0..input.chars().filter(|c| *c == 'g').count() {
        rearranged_input.push('g');
    }
    for _ in 0..input.chars().filter(|c| *c == 'y').count() {
        rearranged_input.push('y');
    }
    for _ in 0..input.chars().filter(|c| *c == 'o').count() {
        rearranged_input.push('o');
    }
    let mut pos = 0;
    let mut length_travelled = 0;
    for c in rearranged_input.chars() {
        length_travelled += 1;
        pos = (pos + 1) % waypoints.len();
        while waypoints[pos] != c {
            pos = (pos + 1) % waypoints.len();
            length_travelled += 1;
        }
    }
    println!("{length_travelled}");
}
