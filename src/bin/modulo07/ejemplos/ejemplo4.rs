fn divide(a: i32, b: i32) -> Result<i32, &'static str> {
    if b == 0 {
        Err("No se puede dividir")
    } else {
        Ok(a / b)
    }
}

fn main() {
    match divide(10, 0) {
        Ok(result) => println!("El resultado es:{result}"),
        Err(message) => println!("Error: {message}"),
    }
}
