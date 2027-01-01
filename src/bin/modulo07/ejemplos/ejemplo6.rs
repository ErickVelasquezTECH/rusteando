use std::ptr::null;

fn main() {
    let mut stock_levels: Vec<u32> = Vec::new();

    stock_levels.push(10);
    stock_levels.push(10);
    stock_levels.push(10);
    stock_levels.push(10);

    let prices = vec![1200, 1599, 2000];
    for price in &prices {
        println!("{price} centimos")
    }
    let valor = match prices.get(0) {
        Some(price) => price,
        None => null(),
    };
}
