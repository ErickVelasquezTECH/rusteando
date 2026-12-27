fn main() {
    let palabra = String::from("Erickzazo");
    println!("{}", name_length("Hola"));
    println!("{}", name_length(&palabra));

    println!("{palabra}");
}
fn name_length(name: &str) -> usize {
    name.len()
}
