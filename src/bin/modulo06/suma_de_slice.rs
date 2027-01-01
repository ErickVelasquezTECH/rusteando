fn main() {
    let numbers = [10, 20, 30, 40, 50];
    println!("{}", sum(&numbers));
    println!("{}", sum(&numbers[2..]));
}

fn sum(values: &[i32]) -> i32 {
    let mut sum = 0;
    for value in values {
        sum += value;
    }
    sum
}
