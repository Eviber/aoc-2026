use itertools::Itertools;

pub fn solve(input: &str) -> usize {
    let line = input.split_whitespace().join("");
    min_instructions_len(&line)
}

// si on a qu'une seule couleur, return 1
// si on a deux couleurs adjecentes, elle doivent être telle quelles en instruction (wrap possible)
//
// j'ai l'impression de voir un pattern DP mais je l'ai pas résolu encore.
// si c'est du DP, je présuppose qu'approcher par la fin est plus efficace.
//
// Bon, est-ce qu'on peut bruteforce ?
// Pour la partie 2, clairement pas
//
// Connaître un résultat valide paraît suboptimal, vu qu'on nous demande juste sa taille.
// Le mieux serait d'inférer sa taille sans avoir à le chercher.
//
// Sinon, on pourrait juste avancer progressivement, en laissant des '?' aux endroits nécessaires,
// et étendre le set d'instructions jusqu'à avoir une solution ?
//
// Le problème c'est qu'il va y avoir du backtracking je pense...
//
// Et ce serait là que prendre le problème par la fin aiderait ? ...
//
// Sinon, pour du DP : plutot que d'agrandir le code barre progressivement, peut-être le garder en
// entier, et augmenter le nombre d'instructions, en essayant de maximiser les matchs ?
//
// Mais ça fait pas vraiment DP ça, ce qu'il faudrait c'est avoir un sous problème résolu qui ne
// change pas...
//
// Problème : quelle est le nombre minimal d'instructions pour matcher l'entrée ?
//
// Sous problème ?
// On peut figer les instructions du début. La première instruction doit forcément correspondre à
// la première couleur du code barre.
//
// Si on a des instructions figées, il faut trouver les prochaines instructions contraintes, et
// continuer jusqu'à avoir une solution valide.
//
// Donc en entrée on a un set d'instruction à inclure dans la sortie, et le code barre.
//
//
// Nouvelle idée:
// Diviser le code barre en plusieurs parties de tailles égale (sauf la dernière).
// Vérifier si il est possible de matcher ces parties entre elles.
// Commencer par des parties de taille 1, puis augmenter progressivement jusqu'à ce que ça marche.
//
// C'est pas du DP en fait!
fn min_instructions_len(barcode: &str) -> usize {
    let barcode = barcode.as_bytes();
    for len in 1..barcode.len() {
        if match_chunks(barcode, len) {
            return len;
        }
    }
    unreachable!("The second part solution must be less than the size of the input");
}

fn match_chunks(barcode: &[u8], len: usize) -> bool {
    let chunks = barcode.chunks(len);
    let mut instr = vec!['?'; len];
    for chunk in chunks {
        // print!("{} <- {}: ", String::from_iter(&instr), String::from_utf8_lossy(chunk));
        instr = if let Some(instr) = merge_chunks(chunk, instr) {
            // println!("{}", String::from_iter(&instr));
            instr
        } else {
            // println!("NO");
            return false;
        }
    }
    println!("Match found : {}", String::from_iter(instr));
    // println!();
    true
}

fn merge_chunks(chunk: &[u8], mut dst: Vec<char>) -> Option<Vec<char>> {
    for (dst, chunk) in dst.iter_mut().zip(chunk) {
        let chunk = *chunk as char;
        if *dst == '?' {
            *dst = chunk;
            continue;
        }
        if chunk != '?' && *dst != chunk {
            return None;
        }
    }
    Some(dst)
}
