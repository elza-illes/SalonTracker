mod db;

fn main(){
    let mut client = match db::connect(){
        Ok(client) => client,
        Err(error) => {
            db::print_error(&error);
            println!("Could not connect. Did you run docker compose up?");
            return;
        }
    };

    match db::initialize_db(&mut client){
        Ok(()) => println!("Database is ready."),
        Err(error) => {
            db::print_error(&error);
            println!("Could not set up the database.");
            
        }
    }
}