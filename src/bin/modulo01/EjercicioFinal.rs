fn main() {
    let nombre: &str = "Ordenador"; //Contiene texto literal, que inicialmente no se necesita modificar
    let precio: f64 = 1400.00; // Permite representar decimales
    let stock: u32 = 10; // Representa unidades enteras sin negativos
    let codigo_categoria: u32 = 100; //Es adecuado si los codigos no empiezan con 0
    let disponible: bool = true; // SOlo permite true o false

    println!("Nombre: {}", nombre);
    println!("Precio: {}", precio);
    println!("Stock: {}", stock);
    println!("Codigo: {}", codigo_categoria);
    if disponible {
        println!("Disponible: Si")
    } else {
        println!("Disponible: No")
    }

    let mut nombre = nombre.to_string(); //Permite ampliar el texto usando push_str().
    nombre.push_str(" ASUS");
    println!("Nuevo nombre: {}", nombre)
}
