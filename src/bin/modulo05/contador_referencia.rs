fn main() {
    let mut number: i32 = 1;
    increment(&mut number);
    increment(&mut number);
    increment(&mut number);
    increment(&mut number);
    increment(&mut number);
    increment(&mut number);
    increment(&mut number);
    increment(&mut number);
    println!("{number}");
}
fn increment(counter: &mut i32) {
    *counter += 1;
    //Aparece * porque estamos cambiando el valor del propietario a quien hacemos referencia .
}
