struct Product {
    id: u32,
    name: String,
    price_cents: u32,
    stock: u32,
}

fn main() {
    let mut products: Vec<Product> = Vec::new();

    products.push(Product {
        id: 1,
        name: String::from("Cerveza"),
        price_cents: 4,
        stock: 3,
    });
    products.push(Product {
        id: 2,
        name: String::from("Ron"),
        price_cents: 4,
        stock: 1,
    });

    let mut opt: u32;

    loop {
        show_menu();
        opt = read_u32();
        match opt {
            1 => list_show(&products),
            2 => {
                println!("Introduce el ID del producto que deseas buscar");
                let id = read_u32();
                let new_product = find_product_by_id(id, &products);
                match new_product {
                    Some(product) => {
                        println!(
                            "ID: {}, Nombre: {}, precio: {}, stock: {}",
                            product.id, product.name, product.price_cents, product.stock
                        );
                    }
                    None => println!("No se encuentra el producto"),
                }
            }
            3 => {
                println!("Introduce el ID del producto que deseas buscar");
                let id = read_u32();
                println!("Introduce la cantidad que deseas retirar ");
                let retirar_unidades = read_u32();
                let result = change_stock_product(id, retirar_unidades, &mut products);
                if result {
                    println!("Cambio exitoso!")
                } else {
                    println!("No existe el producto o no hay suficiente stock")
                }
            }
            4 => {
                break;
            }
            _ => println!("Opcion invalida"),
        }
    }
}

fn list_show(products: &[Product]) {
    if products.is_empty() {
        println!("No existen productos");
        return;
    }

    products.iter().for_each(|product| {
        println!(
            "ID: {}, Nombre: {}, precio: {}, stock: {}",
            product.id, product.name, product.price_cents, product.stock
        );
    });
}

fn find_product_by_id(id: u32, products: &[Product]) -> Option<&Product> {
    products.iter().find(|p| p.id == id)
}

fn find_product_by_id_mut(id: u32, products: &mut [Product]) -> Option<&mut Product> {
    products.iter_mut().find(|p| p.id == id)
}

fn change_stock_product(id: u32, stock_new: u32, products: &mut [Product]) -> bool {
    if let Some(product) = products.iter_mut().find(|p| p.id == id) {
        if product.stock >= stock_new {
            product.stock = product.stock - stock_new;
            return true;
        }
    }
    false
}

fn show_menu() {
    println!("ELIGE UNA OPCION");
    println!("1. Listar productos y mostrar sus datos");
    println!("2. Buscar producto por ID");
    println!("3. Modificar stock de un producto por ID");
    println!("4. Salir");
}

fn read_string() -> String {
    let mut input = String::new();

    std::io::stdin()
        .read_line(&mut input)
        .expect("Error al leer la entrada");

    input.trim().to_string()
}

fn read_u32() -> u32 {
    loop {
        let input = read_string();

        match input.parse::<u32>() {
            Ok(number) => return number,
            Err(_) => println!("Introduce un numero valido positivo"),
        }
    }
}
