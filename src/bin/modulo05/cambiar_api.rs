fn main() {
    let word = String::from("Hola");
    //antes consumido(word) fue necesarioa gregar & para el &str
    consumido(&word);
    println!("{}", word)
}
//Antes fn consumido(wordzito: String)
fn consumido(wordizito: &str) {
    println!("{}", wordizito)
}
