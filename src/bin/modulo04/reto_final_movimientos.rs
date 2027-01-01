fn main() {
    let producto = crear_nombre();
    let mut descripcion = String::from("Nada");
    descripcion_change(&mut descripcion);
    show(&descripcion);
}

fn crear_nombre() -> String {
    "Portatil".to_string()
}

fn descripcion_change(descripcion_temp: &mut String) {
    *descripcion_temp = String::from("Nueva descripcion");
}

fn show(descripcion: &str) {
    println!("{descripcion}")
}
