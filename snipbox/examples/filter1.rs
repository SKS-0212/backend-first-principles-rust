fn keep(n: u64, at_least: Option<u64>) -> bool {
    match at_least {
        Some(min) => n >= min,
        None => true,
    }
}

fn main() {
    let items: Vec<u64> = (1..=10).collect();
    let at_least: Option<u64> = Some(5);

    let right: Vec<u64> = items
        .iter()
        .copied()
        .filter(|n| keep(*n, at_least))
        .take(3)
        .collect();
    let wrong: Vec<u64> = items
        .iter()
        .copied()
        .take(3)
        .filter(|n| keep(*n, at_least))
        .collect();

    let all: Vec<u64> = items
        .iter()
        .copied()
        .filter(|n| keep(*n, None))
        .take(3)
        .collect();

    println!("filter, then take 3: {right:?}",);
    println!("take 3, then filter: {wrong:?}");
    println!("no filter, take 3: {all:?}");
}
