fn main() {
    let mut numbers = [10, 20, -10, 30];
    negativo_a_cero(&mut numbers);
    println!("{numbers:?}")
}
fn negativo_a_cero(numbers: &mut [i32]) {
    for number in numbers {
        if *number < 0 {
            *number = 0;
        }
    }
}
