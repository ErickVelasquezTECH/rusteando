fn main() {
    let numero_secreto: u8 = 5;
    let intentos: [u8; 4] = [1, 7, 10, 5];

    for numero in intentos {
        if numero < numero_secreto {
            println!("El número {numero} se queda corto.");
        } else if numero > numero_secreto {
            println!("El número {numero} se pasa.");
        } else {
            println!("¡Correcto! El número secreto es {numero}.");
            break;
        }
    }
}