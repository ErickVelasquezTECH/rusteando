fn main(){
    for number in 1..=20  {
        if is_even(number) {
            println!("El numero {number} es par")
        }else {
            println!("El numero {number} no es par")
        }
    }
}
fn is_even(number: i32)-> bool{
    number%2==0
}