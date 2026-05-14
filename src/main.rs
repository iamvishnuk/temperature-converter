use std::io;

fn celcius_to_fahrenheit(c: f64) -> f64 {
    (c * 9.0 / 5.0) + 32.0
}

fn fahrenheit_to_celcius(f: f64) -> f64 {
    (f - 32.0) * 5.0 / 9.0
}

fn main() {
    let mut input = String::new();

    println!("Enter the temperature ?.");

    io::stdin()
        .read_line(&mut input)
        .expect("Failed to read input");

    let temp: f64 = input.trim().parse().expect("Please enter a number");

    input.clear();

    println!("Choose conversion:");
    println!("1. Celcius to fahrenheit.");
    println!("2. Fahrenheit to celcius.");

    io::stdin()
        .read_line(&mut input)
        .expect("Failed to read input");

    let choice: i32 = input.trim().parse().unwrap();

    if choice == 1 {
        let result = celcius_to_fahrenheit(temp);
        println!("{temp}°C = {result}°F");
    } else if choice == 2 {
        let result = fahrenheit_to_celcius(temp);
        println!("{temp}°F = {result}°C");
    } else {
        println!("Invalide selection!.")
    }
}
