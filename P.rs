use std::io;

fn main() {
    println!("===== Rust Calculator =====");

    let mut input = String::new();

    println!("Enter first number:");
    io::stdin().read_line(&mut input).unwrap();
    let a: f64 = input.trim().parse().unwrap();

    input.clear();

    println!("Enter operator (+, -, *, /):");
    io::stdin().read_line(&mut input).unwrap();
    let operator = input.trim().to_string();

    input.clear();

    println!("Enter second number:");
    io::stdin().read_line(&mut input).unwrap();
    let b: f64 = input.trim().parse().unwrap();

    let result = match operator.as_str() {
        "+" => Some(a + b),
        "-" => Some(a - b),
        "*" => Some(a * b),
        "/" if b != 0.0 => Some(a / b),
        "/" => {
            println!("Error: Division by zero!");
            None
        }
        _ => {
            println!("Invalid operator!");
            None
        }
    };

    if let Some(value) = result {
        println!("Result: {} {} {} = {}", a, operator, b, value);
    }
}
