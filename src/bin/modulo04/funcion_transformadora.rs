fn main() {
    let task = String::from("Tarea 1");
    println!("{task}");

    let revisado = añadir(task);
    println!("{revisado}");
    //     println!("{task}");
}

fn añadir(mut word: String) -> String {
    word.push_str(" (revisado)");
    word
}

