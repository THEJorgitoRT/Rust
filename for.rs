use std::io;

fn main() {

    let mut line = String::new();
    io::stdin()
        .read_line(&mut line)
        .expect("Error leyendo entrada");

    let n: u64 = match line.trim().parse() {
        Ok(v) => v,
        Err(_) => {
            eprintln!("Entrada no es un número válido");
            return;
        }
    };

    // Suma los números menores que n: 0 + 1 + ... + (n-1)
    let mut sum: u64 = 0;
    for item in 0..n {
        sum += item;
    }

    println!("La suma de los números menores que {} es: {}", n, sum);
}