fn main() {
    let mut stock: u32 = 10;

    if stock_exist(&stock) {
        println!("Existe stock")
    } else {
        println!("No existe stock")
    }

    add_stock(10, &mut stock);
    println!("El nuevo stock es: {}", stock)
}
fn stock_exist(stock_reference: &u32) -> bool {
    *stock_reference > 0
}
fn add_stock(new_stock: u32, stock_reference: &mut u32) {
    *stock_reference += new_stock
}
