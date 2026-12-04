fn main(){
    let n1: i32=9;
    let n2: i32=5;

    let sum=n1+n2;
    let sub=n1-n2;
    let prod=n1*n2;
    let int_div=n1/n2;
    let float_div=n1 as f64 / n2 as f64;
    let rem=n1%n2;

    println!("Suma: {}", sum);
    println!("Resta: {}", sub);
    println!("Producto: {}", prod);
    println!("Division entera: {}", int_div);
    println!("Division decimal: {}", float_div);
    println!("Modulo: {}", rem);



}