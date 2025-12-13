use std::io;

fn main() {
    println!("O número secreto é!");

    println!("Por favor, digite o seu palpite.");

    let mut guess = String::new();

    io::stdin()
        .read_line(&mut guess)
        .expect("Erro ou ler seu palpite.");

    println!("Seu palpite é: {guess}");
}
