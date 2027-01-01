fn main() {
    let palabra = String::from("RustRover");

    let porcion = &palabra[..3];

    println!("{porcion}")
}
