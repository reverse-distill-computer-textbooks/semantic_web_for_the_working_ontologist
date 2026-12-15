//! Ground implications in a small, fixed inventory ontology.
//! See the paired Python example for the mapping of atoms to triples.
const RULES: [(usize,usize);4] = [(0,1),(1,2),(1,3),(3,4)];
fn closure(mut facts: u32) -> u32 {
    loop {
        let previous = facts;
        for (a,b) in RULES {
            if facts & (1 << a) != 0 { facts |= 1 << b; }
        }
        if previous == facts { return facts; }
    }
}
fn main() {
    print!("derived:");
    let facts = closure(1);
    for i in 0..5 {
        if facts & (1 << i) != 0 { print!(" {i}"); }
    }
    println!();
}
#[test]
fn check_models() {
    for seed in 0..32 {
        let expected = (0..32).filter(|m| (m & seed)==seed &&
            RULES.iter().all(|&(a,b)| m & (1<<a)==0 || m & (1<<b)!=0))
            .fold(31, |a,m| a & m);
        assert_eq!(closure(seed),expected);
    }
}
