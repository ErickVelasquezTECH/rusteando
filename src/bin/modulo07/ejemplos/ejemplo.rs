#[derive(Debug)]
struct Product {
    id: u32,
    name: String,
    prince_cents: u32,
    stock: u32,
}

impl Product {
    fn increment_stock(&mut self) {
        self.stock += 1;
    }
}

fn main() {
    let mut product = Product {
        id: 1,
        name: String::from("Cerveza"),
        prince_cents: 10,
        stock: 1,
    };
    println!("{}: {} unidades", product.name, product.stock);
    product.increment_stock();
    println!("{}: {} unidades", product.name, product.stock);
}
