use std::io;

fn main() {
    println!("Calculator");

    loop {
        println!("What operation do you want to do");

        println!("1 sum");
        println!("2 sub");
        println!("3 mult");
        println!("4 divide");
        println!("5 exit");

        let mut selection = String::new();

        io::stdin()
            .read_line(&mut selection)
            .expect("introduce a correct operation");

        let chose: i32 = match selection.trim().parse() {
            Ok(num) => num,
            Err(_) => continue,
        };

        if chose == 5 {
            break;
        }

        if !(1..=4).contains(&chose) {
            println!("Invalid choice, please pick 1-4");
            continue;
        }

        let num1 = match read_number("introduce the first number") {
            Some(num) => num,
            None => continue,
        };

        let num2 = match read_number("introduce the second number") {
            Some(num) => num,
            None => continue,
        };

        match chose {
            1 => println!("Result: {}", sum(num1, num2)),
            2 => println!("Result: {}", sub(num1, num2)),
            3 => println!("Result: {}", mult(num1, num2)),
            4 => match divide(num1, num2) {
                Some(result) => println!("Result: {result}"),
                None => println!("Cannot divide by zero"),
            },
            _ => println!("Invalid choice, please pick 1-4"),
        }
    }
}

fn read_number(prompt: &str) -> Option<f64> {
    println!("{prompt}");
    let mut input = String::new();
    io::stdin()
        .read_line(&mut input)
        .expect("introduce a correct number");

    match input.trim().parse() {
        Ok(num) => Some(num),
        Err(_) => {
            println!("Invalid number");
            None
        }
    }
}

fn sum(num1: f64, num2: f64) -> f64 {
    num1 + num2
}

fn sub(num1: f64, num2: f64) -> f64 {
    num1 - num2
}

fn mult(num1: f64, num2: f64) -> f64 {
    num1 * num2
}

fn divide(num1: f64, num2: f64) -> Option<f64> {
    if num2 == 0.0 { None } else { Some(num1 / num2) }
}
