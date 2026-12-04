fn celsius_to_fahrenheit(celsius: f64) -> f64 {
    celsius * 9.0 / 5.0 + 32.0
}


fn main() {
    for degrees in [5.0, 18.0, 30.0] {
        let fahrenheit = celsius_to_fahrenheit(degrees);
        println!("{degrees} °C = {fahrenheit:.1} °F");
    }
}