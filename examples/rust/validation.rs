use std::collections::BTreeSet;
type Row<'a> = (&'a str,&'a str,&'a str);
fn failures<'a>(rows: &[Row<'a>]) -> Vec<&'a str> {
    let items = rows.iter().filter(|&&(_,p,o)| p=="type" && o=="Item")
        .map(|&(s,_,_)|s).collect::<BTreeSet<_>>();
    items.into_iter().filter(|&s| rows.iter().filter(|&&(x,p,_)| x==s && p=="shelf")
        .map(|&(_,_,o)|o).collect::<BTreeSet<_>>().len()!=1).collect()
}
fn main() {
    let rows = [("kit","type","Item"),("kit","shelf","A"),("kit","shelf","A"),("meter","type","Item")];
    println!("invalid: {}",failures(&rows).join(" "));
}
#[test]
fn exhaustive_snapshots() {
    for item in [false,true] {
        for a in 0..3 {
            for b in 0..3 {
                let mut rows = if item {vec![("kit","type","Item")]} else {vec![]};
                rows.extend(vec![("kit","shelf","A");a]);
                rows.extend(vec![("kit","shelf","B");b]);
                assert_eq!(!failures(&rows).is_empty(),item && ((a==0)==(b==0)));
            }
        }
    }
}
