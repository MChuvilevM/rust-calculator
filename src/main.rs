mod calculator;

use calculator::{calculate, Operation};
use std::io::{self, Write};

fn read_number(prompt: &str) -> Result<f64, String> {
    print!("{prompt}");
    io::stdout().flush().map_err(|error| error.to_string())?;

    let mut input = String::new();
    io::stdin()
        .read_line(&mut input)
        .map_err(|error| error.to_string())?;

    input
        .trim()
        .parse::<f64>()
        .map_err(|_| "Please enter a valid number.".to_string())
}

fn read_operation() -> Result<Operation, String> {
    print!("Operation (+, -, *, /): ");
    io::stdout().flush().map_err(|error| error.to_string())?;

    let mut input = String::new();
    io::stdin()
        .read_line(&mut input)
        .map_err(|error| error.to_string())?;

    Operation::from_symbol(&input)
        .ok_or_else(|| "Unsupported operation. Use +, -, *, or /.".to_string())
}

fn run() -> Result<(), String> {
    println!("Rust Calculator");
    println!("---------------");

    let left = read_number("First number: ")?;
    let operation = read_operation()?;
    let right = read_number("Second number: ")?;

    match calculate(left, operation, right) {
        Some(result) => println!("Result: {result}"),
        None => return Err("Cannot divide by zero.".to_string()),
    }

    Ok(())
}

fn main() {
    if let Err(error) = run() {
        eprintln!("Error: {error}");
        std::process::exit(1);
    }
}
