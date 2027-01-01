enum ProductStatus {
    Available,
    OutOfStock,
    Discounted,
}

struct Product {
    id: u32,
    name: String,
    stock: u32,
    price_cents: u32,
    status: ProductStatus,
}
impl Product {
    fn new(id: u32, name: String, stock: u32, price_cents: u32, status: ProductStatus) -> Self {
        Self {
            id,
            name,
            stock,
            price_cents,
            status,
        }
    }

    fn is_available(&self) -> bool {
        self.stock > 0
    }

    fn sell(&mut self, quantity: u32) -> bool {
        if self.stock == 0 || self.stock < quantity {
            return false;
        }
        self.stock -= quantity;
        true
    }

    fn restock(&mut self, quantity: u32) {
        self.stock += quantity
    }
}

fn main() {
    let producto_uno = Product::new(
        1,
        String::from("Botellita"),
        2,
        30,
        ProductStatus::Available,
    );
    match &producto_uno.status {
        ProductStatus::Available => println!("Disponible"),
        ProductStatus::Discounted => println!("Descuento"),
        ProductStatus::OutOfStock => println!("NO Disponible"),
    }
}
