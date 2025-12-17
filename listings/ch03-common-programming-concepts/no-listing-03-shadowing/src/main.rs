fn main() {
    let x = 5;

    let x = x + 1;

    {
        let x = x * 2;
        println!("O valor de X nesse escopo é: {x}");
    }

    println!("O valor de X é: {x}");
}
