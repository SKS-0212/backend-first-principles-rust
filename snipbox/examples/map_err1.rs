#[derive(Debug)]
enum OrderError {
    TooMany,
    SoldOut,
}

fn status_for(error: OrderError) -> u16 {
    match error {
        OrderError::TooMany => 422,
        OrderError::SoldOut => 409,
    }
}

fn place_order(quantity: u32, in_stock: u32) -> Result<u32, OrderError> {
    if quantity > 10 {
        return Err(OrderError::TooMany);
    }
    if quantity > in_stock {
        return Err(OrderError::SoldOut);
    }
    Ok(quantity * 10)
}

fn order_handler(quantity: u32, in_stock: u32) -> Result<u32, u16> {
    let total: u32 = place_order(quantity, in_stock).map_err(status_for)?;
    Ok(total)
}

fn main() {
    println!("{:?}", order_handler(3, 100));
    println!("{:?}", order_handler(50, 100));
    println!("{:?}", order_handler(5, 2));
}
