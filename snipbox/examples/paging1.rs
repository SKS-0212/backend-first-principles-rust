const MAX_LIMIT: usize = 100;

fn page_of(item: &[u64], page: usize, limit: usize) -> Vec<u64> {
    let limit: usize = limit.clamp(1, MAX_LIMIT);
    let page: usize = page.max(1);

    let skip: usize = (page - 1) * limit;

    item.iter().skip(skip).take(limit).copied().collect()
}

fn main() {
    let items: Vec<u64> = (1..=250).collect();
    println!("page 1:  {:?}", page_of(&items, 1, 20));
    println!("page 3:  {:?}", page_of(&items, 3, 20));
    println!("page 13: {:?}", page_of(&items, 13, 20));
    println!("page 14: {:?}", page_of(&items, 14, 20));
    println!("limit 1000 gives {} items", page_of(&items, 1, 1000).len());
}
