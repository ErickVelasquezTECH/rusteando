fn main(){
    while_sum(4);
    for_sum(4);
}

fn while_sum(number: i32)->(){
    let mut contador=1;
    let mut suma=0;
    while  contador<=number{
        suma=suma+contador;
        contador+=1;
    }
    println!("La suma con while es: {suma}")
}
fn for_sum(number: i32)->(){
    let mut suma=0;
    for number in 1..=number  {
        suma=suma+number;
    }
    println!("La suma con for es: {suma}")
}