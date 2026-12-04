fn main(){
    let opt=5;
    print!("Elige una opcion:\n1.Sumar\n2.Restar\n3.Multiplicar\n");
    match opt {
        1=> println!("Opcion sumar elegida"),
        2=> println!("Opcion restar elegida"),
        3=> println!("Opcion multiplicar elegida"),
        _=> println!("Opcion invalida")
    }
}