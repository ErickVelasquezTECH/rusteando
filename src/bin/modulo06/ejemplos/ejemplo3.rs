
fn find_discount(code: u32)-> Option<u32>{
    if code==100 {
        Some(15)
    }else { 
        None
    }
}
fn main() {
    
    //ejemplo de una funcion que devuelve option
    match find_discount(100) {
        Some(porcent)=>println!("Descuento: {porcent}%"),
        None=>println!("Sin descuento")
    }
    
    //Si solo queremos el some
    let discount=Some(10);
    if let Some(value) =discount{
        println!("Descuento: {value}%")
    }
    
    
}