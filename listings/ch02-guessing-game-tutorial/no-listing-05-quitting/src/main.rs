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

        io::stdin()
            .read_line(&mut guess)
            .expect("Falha em ler seu palpite.");

        let guess: u32 = guess.trim().parse().expect("Please type a number!");

        println!("Seu palpite é: {guess}");

        // ANCHOR: here
        // --snip--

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
// ANCHOR_END: here
