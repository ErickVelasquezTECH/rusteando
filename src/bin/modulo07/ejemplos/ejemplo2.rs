enum Movement {
    Add(u32),
    Remove(u32),
}

fn describe(movement: Movement) {
    match movement {
        Movement::Add(amount) => println!("Añadir {amount}"),
        Movement::Remove(amount) => println!("Retirar {amount}"),
    }
}

enum Category {
    Red,
    White,
    Rose,
}

fn show_category(category: Category) {
    match category {
        Category::Red => println!("Tinto"),
        Category::White => println!("Blanco"),
        Category::Rose => println!("Rosado"),
    }
}

fn main() {}
