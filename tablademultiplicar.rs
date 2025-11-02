use std::io::{self, Write};

fn main() {
    io::stdout().flush().unwrap();

    let mut input = String::new();
    if io::stdin().read_line(&mut input).is_err() {
        eprintln!("Error al leer la entrada");
        return;
    }

    let num: i64 = match input.trim().parse() {
        Ok(n) => n,
        Err(_) => {
            eprintln!("Entrada no válida. Introduzca un número entero.");
            return;
        }
    };

    println!("\nTabla de multiplicar del {}:", num);
    for i in 1..=10 {
        println!("{} x {} = {}", num, i, num * i);
    }
}