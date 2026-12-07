use std::collections::VecDeque;

// 1 - 0
// 2 - 4
// 3 - 156
// 4 - 1521

// 1681 lights, 41 sided square

// The light with ID 1 goes at coordinates 47,30.
// The light with ID 2 goes at coordinates 29,59.
// The light with ID 3 goes at coordinates 56,35.

// What are the coordinates of the light with ID 2026?

pub fn solve(input: &str) -> usize {
    let links = parse_links(input);

    // println!("1 - 2 => {}", dist(&links, 1, 2));
    // println!("2 - 3 => {}", dist(&links, 2, 3));
    // println!("3 - 1 => {}", dist(&links, 3, 1));

    // let d1 = dist(&links, 1, 7);
    // let d2 = dist(&links, 2, 7);
    // let d3 = dist(&links, 3, 7);

    let d1 = dist(&links, 1, |n| n == 2026);
    let d2 = dist(&links, 2, |n| n == 2026);
    let d3 = dist(&links, 3, |n| n == 2026);

    println!("1 - 2026 => {}", d1);
    println!("2 - 2026 => {}", d2);
    println!("3 - 2026 => {}", d3);

    for y in 0_usize..100 {
        for x in 0_usize..100 {
            // if x.abs_diff(11) + y.abs_diff(20) == d1 &&
            // x.abs_diff(10) + y.abs_diff(22) == d2 &&
            // x.abs_diff(12) + y.abs_diff(20) == d3

            if x.abs_diff(47) + y.abs_diff(30) == d1
                && x.abs_diff(29) + y.abs_diff(59) == d2
                && x.abs_diff(56) + y.abs_diff(35) == d3
            {
                println!("{}, {}", x, y);
            }
        }
    }

    println!();

    // The light with ID 2 goes at coordinates 29,59.

    println!("  {}", dist(&links, 2, |n| links[n].len() == 3));
    println!(
        "  {}",
        dist(&links, 2, |n| links[n].len() == 3
            && !shares_border(&links, n, 967))
    );
    println!(
        "  {}",
        dist(&links, 2, |n| links[n].len() == 3
            && !shares_border(&links, n, 967)
            && !shares_border(&links, n, 1658))
    );
    println!(
        "  {}",
        dist(&links, 2, |n| links[n].len() == 3
            && !shares_border(&links, n, 967)
            && !shares_border(&links, n, 1658)
            && !shares_border(&links, n, 417))
    );

    println!();

    // The light with ID 1 goes at coordinates 47,30.

    println!("  {}", dist(&links, 1, |n| links[n].len() == 3));
    println!(
        "  {}",
        dist(&links, 1, |n| links[n].len() == 3
            && !shares_border(&links, n, 902))
    );
    println!(
        "  {}",
        dist(&links, 1, |n| links[n].len() == 3
            && !shares_border(&links, n, 902)
            && !shares_border(&links, n, 758))
    );
    println!(
        "  {}",
        dist(&links, 1, |n| links[n].len() == 3
            && !shares_border(&links, n, 902)
            && !shares_border(&links, n, 758)
            && !shares_border(&links, n, 751))
    );

    //  967 <-> 417
    // 1658 <->  33
    //
    //  902 <-> 1083
    //  758 <-> 751
    //
    //  967, 1083 <<-
    //  417, 902 <<-

    println!();

    println!("{}", shares_border(&links, 967, 902));
    println!("{}", shares_border(&links, 967, 1083));
    println!("{}", shares_border(&links, 967, 758));
    println!("{}", shares_border(&links, 967, 751));

    println!();
    println!("{}", 47 - 29);
    println!("{}", 30 - 59);
    println!();
    println!("{}", shares_border(&links, 1658, 751)); // <- left border

    println!();
    println!(
        "> {}",
        dist(&links, 2026, |n| links[n].len() == 3
            && shares_border(&links, n, 1658))
    );

    println!("{}", shares_border(&links, 1658, 1417));
    0
}

fn shares_border(links: &[Vec<usize>], a: usize, b: usize) -> bool {
    let mut queue = VecDeque::from([a]);
    let mut visited = [false; 2027];
    while let Some(id) = queue.pop_front() {
        if id == b {
            return true;
        }
        if visited[id] {
            continue;
        }
        visited[id] = true;
        for &id in &links[id] {
            if visited[id] || links[id].len() != 3 {
                continue;
            }
            queue.push_back(id);
        }
    }
    false
}

fn dist<T: Fn(usize) -> bool>(links: &[Vec<usize>], src: usize, predicate: T) -> usize {
    let mut queue = VecDeque::from([(0, src)]);
    let mut visited = [false; 2027];
    while let Some((dist, id)) = queue.pop_front() {
        if predicate(id) {
            println!("matched on {id}");
            return dist;
        }
        if visited[id] {
            continue;
        }
        visited[id] = true;
        for &id in &links[id] {
            if visited[id] {
                continue;
            }
            queue.push_back((dist + 1, id));
        }
    }
    unreachable!();
}

fn parse_links(input: &str) -> Vec<Vec<usize>> {
    let mut links = vec![vec![]; 2027];
    for line in input.lines() {
        let (id1, idlist) = line.split_once('-').unwrap();
        let id1: usize = id1.parse().unwrap();
        for idx in idlist.split(',') {
            let idx: usize = idx.parse().unwrap();
            links[id1].push(idx);
            links[idx].push(id1);
        }
    }
    links
}
