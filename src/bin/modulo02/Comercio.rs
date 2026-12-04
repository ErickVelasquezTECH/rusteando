fn main() {
    let mut stock_ordenador: u32 = 10;

    let pedido: u32=10;

    let result=venta(&mut stock_ordenador, pedido);

    if result {
        println!("Venta realizada");
        println!("Stock actual: {}", stock_ordenador)
    }else {
        println!("Venta rechazada");
        println!("Se necesita {} unidades", pedido-stock_ordenador );
        println!("Stock actual: {}", stock_ordenador);
    }
}

fn venta(stock_almacen: &mut u32, pedido_solicitado: u32) -> bool {
    if pedido_solicitado > *stock_almacen {
        false
    }else {
        *stock_almacen=*stock_almacen-pedido_solicitado;
        true
    }
}
