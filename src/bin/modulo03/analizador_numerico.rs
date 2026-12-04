fn main() {
    println!("La suma es: {}", calcula_suma(0,10));
    println!("La cantidad de pares son: {}", cantidad_pares(10,20));
    println!("El mayor es: {}", el_mayor(&[2,4,1,0,10]))
}

fn calcula_suma(rango_inicial: u32, rango_final: u32) -> u32 {
    let mut suma: u32 = 0;
    for number in rango_inicial..=rango_final {
        suma = suma + number;
    }
    suma
}
fn cantidad_pares(rango_inicial: u32, rango_final: u32) -> u32 {
    let mut count_pair = 0;
    for number in rango_inicial..=rango_final {
        if number % 2 == 0 {
            count_pair += 1;
        }
    }
    count_pair
}
fn el_mayor(numbers: &[i32])-> i32{
    let mut maximo=numbers[0];
    for number in numbers {
        if *number > maximo {
            maximo = *number;
        }
    }
    maximo
}
