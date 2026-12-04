fn main(){
    let edad: u8= 26;
    let entrada: bool=true;
    let bloqueo: bool=true;

    println!("{}", acceso(edad, entrada, bloqueo));
    println!("{}", acceso(18, true, false));
    println!("{}", acceso(18, false, true));
    println!("{}", acceso(18, false, false));
    println!("{}", acceso(16, true, false));


}

fn acceso(edad: u8, entrada: bool, bloqueo: bool)-> String{
    if bloqueo || edad<18 || !entrada{
         "Acceso denegado".to_string()
    }else if edad>=18 && entrada && !bloqueo {
        "Acceso permitido".to_string()
    }else {
        "Acceso denegado".to_string()
    }
}
