fn main() {
    let mut error = String::from("error");

    add_suffix(&mut error);
    add_suffix(&mut error);
    println!("{error}")
}

fn add_suffix(descripcion: &mut String) {
    descripcion.push_str(" (actualizado)");
}
