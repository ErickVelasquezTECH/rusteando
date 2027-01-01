fn main() {
    let numbers = [10, 20, 30, 40, 50];
    //primeros dos
    let primer_slice = &numbers[..2];
    println!("{primer_slice:?}");
    //ultimos tres
    let segundo_slice = &numbers[2..];
    println!("{segundo_slice:?}");
    //todos
    let tercer_slice = &numbers[..];
    println!("{tercer_slice:?}")
}
