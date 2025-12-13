use std::cmp::Ordering;
use std::io;

use rand::Rng;

fn main() {
    println!("Adivinhe o número!");

    let secret_number = rand::thread_rng().gen_range(1..=100);

    println!("O número secreto é: {secret_number}");

    loop {
        println!("Por favor, digite seu palpite.");

        let mut guess = String::new();

        // ANCHOR: here
        // --snip--

        io::stdin()
            .read_line(&mut guess)
            .expect("Falha em ler seu palpite.");

        // ANCHOR: ch19
        let guess: u32 = match guess.trim().parse() {
            Ok(num) => num,
            Err(_) => continue,
        };
        // ANCHOR_END: ch19

        println!("Seu palpite é: {guess}");

        // --snip--
        // ANCHOR_END: here

        match guess.cmp(&secret_number) {
            Ordering::Less => println!("Seu palpite é menor que o número secreto!"),
            Ordering::Greater => println!("Seu palpite é maior que o número secreto!"),
            Ordering::Equal => {
                println!("Você acertou!");
                break;
            }
        }
    }
}
