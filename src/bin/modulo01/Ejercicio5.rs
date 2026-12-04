fn main() {
    let name: &str="Erick";
    let mut surname=String::from("Velasquez");
    surname.push_str(" Mamani");

    println!("{} {}", name, surname)

}