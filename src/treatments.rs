use crate::input::read_text;
use postgres::Client;

pub fn show_menu(_client: &mut Client) {
    loop {
        println!();
        println!("--- Treatments ---");
        println!("1. Add treatment");
        println!("2. Retire");
        println!("3. Search treatments");
        println!("0. Back");

        let choice = read_text("Choose an option:");
        match choice.as_str() {
            "1" => println!("Not implemented yet."),
            "2" => println!("Not implemented yet."),
            "3" => println!("Not implemented yet."),
            "0" => return,
            _ => println!("Unknown option."),
        }
    }
}
