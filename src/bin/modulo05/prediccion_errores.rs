fn main() {
    let mut number = 10;

    let reference = &number;
    println!("{reference}");
    let reference_mut = &mut number;

    *reference_mut += 1;
}
