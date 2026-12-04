fn main(){
    let nota: f64= 6.0;

    println!("{}", resultado_nota(nota));
    println!("{}", resultado_nota(5.0));
    println!("{}", resultado_nota(4.9));
    println!("{}", resultado_nota(10.0));
    println!("{}", resultado_nota(8.0));
    println!("{}", resultado_nota(100.0));


}
fn resultado_nota(nota: f64)-> String{
    match nota {
        0.0..5.0=>"Suspenso xd".to_string(),
        5.0..=10.0=> "Aprobado".to_string(),
        _=>"Nota fuera de rango".to_string()
    }
}