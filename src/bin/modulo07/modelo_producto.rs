use std::collections::HashMap;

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

    fn remove_stock(&mut self, quantity: u32) -> Result<(), String> {
        if self.stock == 0 || self.stock < quantity {
            return Err(String::from("No hay stock suficiente"));
        }
        self.stock -= quantity;
        Ok(())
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

    let mut stock_by_id: HashMap<u32, u32> = HashMap::new();
    stock_by_id.insert(1, 20);
    stock_by_id.insert(2, 30);

    let id: u32 = 1;
    if stock_by_id.contains_key(&id) {
        println!("El producto existe")
    } else {
        println!("El producto no existe")
    }
}

fn find_product_by_id(products: &[Product], id_temp: u32) -> Option<&Product> {
    for product in products {
        if product.id == id_temp {
            return Some(product);
        }
    }
    None
}
