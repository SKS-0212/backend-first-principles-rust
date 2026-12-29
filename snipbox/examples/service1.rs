#[derive(Debug)]
enum OrderError {
    TooMany,
}

fn place_order(quantity: u32) -> Result<u32, OrderError> {
    if quantity > 10 {
        return Err(OrderError::TooMany);
    }
    Ok(quantity * 50)
}

fn order_handler(quantity: u32) -> (u16, String) {
    match place_order(quantity) {
        Ok(total) => (201, format!("order placed, total {total}")),
        Err(OrderError::TooMany) => (422, String::from("at most 10 pre order")),
    }
}

fn main() {
    let small: (u16, String) = order_handler(3);
    let big: (u16, String) = order_handler(50);

    println!("{small:?}");
    println!("{big:?}");
}
