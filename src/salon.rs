use crate::db::print_error;
use crate::input::read_text;
use postgres::{Client, Error};

pub fn show_menu(client: &mut Client) {
    loop {
        println!();
        println!("--- Salons ---");
        println!("1. Add salon");
        println!("2. Close salon");
        println!("3. List salons");
        println!("0. Back");

        let choice = read_text("Choose an option:");
        match choice.as_str() {
            "1" => println!("Not implemented yet."),
            "2" => println!("Not implemented yet."),
            "3" => list_salons(client),
            "0" => return,
            _ => println!("Unknown option."),
        }
    }
}

/// Asks for a city and shows its salons.
fn list_salons(client: &mut Client) {
    let city = read_text("City:");
    match print_salons(client, &city) {
        Ok(()) => println!("End of list."),
        Err(error) => print_error(&error),
    }
}

/// Finds the salons of one city and prints them.
fn print_salons(client: &mut Client, city: &str) -> Result<(), Error> {
    let rows = client.query(
        "SELECT name, address, is_active FROM salon WHERE city = $1 ORDER BY name",
        &[&city],
    )?;
    for row in rows {
        let name: String = row.try_get(0)?;
        let address: String = row.try_get(1)?;
        let is_active: bool = row.try_get(2)?;
        let status = if is_active { "active" } else { "closed" };
        println!("{name}, {address} ({status})");
    }
    Ok(())
}
