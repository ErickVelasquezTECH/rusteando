fn main() {
    let numbers = [1, 2, 3, 4];

    let referencia: &[i32] = &numbers[..=2];
    println!("{referencia:?}");

    let word = "año";
    let first = &word[..3];
    println!("{first}");

    let word = "año";
    for letter in word.chars() {
        println!("{letter}");
    }
}

