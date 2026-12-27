use std::io;
use std::process;

///shows a question and returns what the user typed.
pub fn read_text(question: &str) -> String {
    loop {
        println!("{question}");
        let mut line = String::new();
        match io::stdin().read_line(&mut line) {
            Ok(0) => {
                println!("Input was closed. Goodbye!");
                process::exit(0);
            }
            Ok(_) => return line.trim().to_string(),
            Err(error) => println!("Could not read that: {error}"),
        }
    }
}

///Keeps asking until the user types a whole number.
pub fn read_number(question: &str) -> i32 {
    loop {
        let text = read_text(question);
        match text.parse::<i32>() {
            Ok(number) => return number,
            Err(_) => println!("Please type a whole number."),
        }
    }
}
