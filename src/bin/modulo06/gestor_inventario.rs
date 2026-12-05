use std::process::id;

struct Product {
    id: u32,
    name: String,
    price_cents: u32,
    stock: u32,
}

fn main() {}

fn list_show(products: &[Product]) {
    if products.is_empty() {
        println!("No existen productos");
        return;
    }

    products.iter().for_each(|product| {
        println!(
            "ID: {}, Nombre: {}, precio: {}, stock: {}",
            product.id,
            product.name,
            product.price_cents,
            product.stock
        );
    });
}

fn find_product_by_id(id: u32, products: &[Product]) -> Option<&Product> {
    products.iter().find(|p| p.id == id)
}

fn change_stock_product(id: u32, stock_new: u32, products: &mut [Product]) -> bool {
    if let Some(product) = products.iter_mut().find(|p| p.id == id) {
        product.stock = stock_new;
        return true;
    }
    false
}




fn show_menu() {
    println!("ELIGE UNA OPCION");
    println!("1. Listar productos y mostrar sus datos");
    println!("2. Buscar producto por ID");
    println!("3. Modificar stock de un producto por ID");
    println!("ELIGE UNA OPCION");
}
