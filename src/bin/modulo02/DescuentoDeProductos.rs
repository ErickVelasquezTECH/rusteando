fn main(){
    let precio: f64=100.0;
    let descuento: f64=30.0;
    let clasificacion_descuento=if descuento>75.0 {
        "Alto"
    }else if descuento>25.0 {
        "Medio"
    }else {
        "bajo"
    };
    let precio_final=aplicacion_descuento(precio, descuento);

    println!("{}",precio_final);
    println!("Descuento {}", clasificacion_descuento)
}

fn aplicacion_descuento(precio: f64, descuento: f64)-> f64{
    let precio_descuento=precio*(descuento/100.0);
    precio-precio_descuento
}