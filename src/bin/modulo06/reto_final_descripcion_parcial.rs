fn main() {
    let texto = String::from("HolaErick");
    let texto1 = String::from("");
    let texto2 = String::from("Hola Erick");

    println!("{}", descripcion_parcial(&texto));
    println!("{}", descripcion_parcial(&texto1));
    println!("{}", descripcion_parcial(&texto2));
}
fn descripcion_parcial(palabra: &str) -> &str {
    for (index, byte) in palabra.bytes().enumerate() {
        if byte == b' ' {
            return &palabra[..index];
        }
    }
    palabra
}
