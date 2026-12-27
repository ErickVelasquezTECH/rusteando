fn main() {
    let text=String::from("Rust");
    let text1=String::from("año");
    let text2=String::from("🦀");

    //cuenta bytes
    println!("{}", text.len());
    println!("{}", text1.len());
    println!("{}", text2.len());

    
    //cuenta caracteres
    println!("{}", text.chars().count());
    println!("{}", text1.chars().count());
    println!("{}", text2.chars().count());
    
    
}