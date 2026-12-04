fn main(){
    print_table(10);
}
fn print_table(number: i32)->(){
    for temp_number in 1..=10 {
        println!("{}",number*temp_number);
    }
}