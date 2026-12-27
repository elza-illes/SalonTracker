mod analysis;
mod appointments;
mod db;
mod input;
mod salon;
mod staff;
mod treatments;

use postgres::Client;

fn main() {
    let mut client = match db::connect() {
        Ok(client) => client,
        Err(error) => {
            db::print_error(&error);
            println!("Could not connect. Did you run docker compose up?");
            return;
        }
    };

    match db::initialize_db(&mut client) {
        Ok(()) => show_main_menu(&mut client),
        Err(error) => {
            db::print_error(&error);
            println!("Could not set up the database.");
        }
    }
}

fn show_main_menu(client: &mut Client) {
    loop {
        println!();
        println!("=== SalonTracker ===");
        println!("1. Salons (admin)");
        println!("2. Treatments (admin)");
        println!("3. Staff (admin)");
        println!("4. Appointments (customer)");
        println!("5. Analysis (market researcher)");
        println!("0. Exit");

        let choice = input::read_text("Choose an option:");
        match choice.as_str() {
            "1" => salon::show_menu(client),
            "2" => println!("Show menu here"), //treatments::show_menu(client)
            "3" => println!("Show menu here"), //staff::show_menu(client),
            "4" => println!("Show menu here"), //appointments::show_menu(client),
            "5" => println!("Show menu here"), //analysis::show_menu(client),
            "0" => {
                println!("Goodbye!");
                return;
            }
            _ => println!("Unknown option."),
        }
    }
}
