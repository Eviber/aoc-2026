pub fn solve(input: &str) -> i64 {
    let waypoints = ['r', 'o', 'y', 'g', 'b', 'v'];
    let mut pos = 0;
    let mut length_travelled = 0;
    for c in input.chars() {
        length_travelled += 1;
        pos = (pos + 1) % waypoints.len();
        while waypoints[pos] != c {
            pos = (pos + 1) % waypoints.len();
            length_travelled += 1;
        }
    }
    length_travelled
}
