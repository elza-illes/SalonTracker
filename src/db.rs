use postgres::{Client, Error, NoTls};

const DB_URL: &str = "host=localhost port=5432 user=postgres password=wearenotfailing";
const SCHEMA_SQL: &str = include_str!("schema.sql");
const SEED_SQL: &str = include_str!("seed.sql");

///Opens the connection to the local PostgreSQL database.
pub fn connect() -> Result<Client, Error> {
    Client::connect(DB_URL, NoTls)
}

///Creates the tables and loads the sample data, but only if the database is empty
pub fn initialize_db(client: &mut Client) -> Result<(), Error> {
    if is_db_empty(client)? {
        println!("Empty database found, setting it up...");
        let mut transaction = client.transaction()?;
        transaction.batch_execute(SCHEMA_SQL)?;
        transaction.batch_execute(SEED_SQL)?;
        transaction.commit()?;
    }
    Ok(())
}

///The database is empty if it has no tables of ours yet.
fn is_db_empty(client: &mut Client) -> Result<bool, Error> {
    let row = client.query_one(
        "SELECT COUNT(*) FROM information_schema.tables WHERE table_schema = 'public'",
        &[],
    )?;
    let table_count: i64 = row.try_get(0)?;
    Ok(table_count == 0)
}

///Prints a readable message for a database error
pub fn print_error(error: &Error) {
    match error.as_db_error() {
        Some(db_error) => println!("Database error: {}", db_error.message()),
        None => println!("Error: {error}"),
    }
}
