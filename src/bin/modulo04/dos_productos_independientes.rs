fn main() {
    let cadena1 = String::from("Hola");
    let mut cadena2 = cadena1.clone();
    cadena2.push_str(" Erick");
    println!("{cadena1}");
    println!("{cadena2}");
}

