use serde::Serialize;

#[derive(Serialize)]
struct NumberPage {
    data: Vec<u64>,
    page: usize,
    limit: usize,
    total: usize,
}

fn main() {
    let items: Vec<u64> = (1..=45).collect();
    let page: usize = 3;
    let limit: usize = 20;

    let total: usize = items.len(); // 45, all of them
    let data: Vec<u64> = items
        .into_iter()
        .skip((page - 1) * limit)
        .take(limit)
        .collect();

    let body: NumberPage = NumberPage {
        data,
        page,
        limit,
        total,
    };
    println!("{}", serde_json::to_string(&body).unwrap());
}
