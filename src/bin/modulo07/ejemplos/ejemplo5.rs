fn main() {
    let input = "a";

    let number: u32;

    match input.parse::<u32>() {
        Ok(result_number) => {
            number = result_number;
            println!("{number}")
        }
        Err(error) => println!("Error: {error}"),
    }
}
