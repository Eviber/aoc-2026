pub fn solve(input: &str) -> usize {
    let mut res = 0;
    for line in input.lines() {
        let len = min_instructions_len(line);
        res += len;
    }
    res
}

use itertools::Itertools;

// si on a qu'une seule couleur, return 1
// si on a deux couleurs adjecentes, elle doivent être telle quelles en instruction (wrap possible)
//
// j'ai l'impression de voir un pattern DP mais je l'ai pas résolu encore.
// si c'est du DP, je présuppose qu'approcher par la fin est plus efficace.
//
// Bon, est-ce qu'on peut bruteforce ?
fn min_instructions_len(barcode: &str) -> usize {
    let barcode = barcode.trim_matches('?');
    if barcode.is_empty() {
        return 1;
    }
    let colors: Vec<char> = unique_colors(barcode);
    for len in 1..barcode.len() {
        // Oui, on peut.
        let combs = itertools::repeat_n(colors.iter().copied(), len).multi_cartesian_product();
        for comb in combs {
            if instr_matches(barcode, &comb) {
                return len;
            }
        }
    }
    barcode.len()
}

fn unique_colors(barcode: &str) -> Vec<char> {
    let mut colors = Vec::new();
    for c in barcode.chars() {
        if c == '?' || colors.contains(&c) {
            continue;
        }
        colors.push(c);
    }
    colors
}

fn instr_matches(barcode: &str, instr: &[char]) -> bool {
    if instr.is_empty() {
        return false;
    }
    let mut i = 0;
    for c in barcode.chars() {
        if c != '?' && c != instr[i] {
            return false;
        }
        i = (i + 1) % instr.len();
    }
    true
}
