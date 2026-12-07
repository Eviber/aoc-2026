use std::collections::VecDeque;

// 1 - 0
// 2 - 4
// 3 - 156
// 4 - 1521

// 1681 lights, 41 sided square

pub fn solve(input: &str) -> usize {
    let links = parse_links(input);

    let mut queue = VecDeque::new();
    let mut visited = [false; 2027];
    for (id, link) in links.iter().enumerate() {
        if link.len() == 2 {
            // corner
            queue.push_back(id);
        }
    }
    let mut last_visited = 0;
    while let Some(id) = queue.pop_front() {
        if visited[id] {
            continue;
        }
        visited[id] = true;
        last_visited = id;
        for &id in &links[id] {
            if visited[id] {
                continue;
            }
            queue.push_back(id);
        }
    }
    last_visited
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
