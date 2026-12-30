use crate::db::print_error;
use crate::input::{read_number, read_text};
use postgres::{Client, Error};

pub fn show_menu(client: &mut Client) {
    loop {
        println!();
        println!("--- Staff ---");
        println!("1. Add staff member");
        println!("2. Promote to manager");
        println!("3. Demote manager");
        println!("4. Assign manager");
        println!("5. Assign skill");
        println!("6. Set working hours");
        println!("7. Deactivate staff member");
        println!("8. Search staff by skill");
        println!("0. Back");

        let choice = read_text("Choose an option:");
        let result = match choice.as_str() {
            "1" => add_staff(client),
            "2" => promote(client),
            "3" => demote(client),
            "4" => assign_manager(client),
            "5" => assign_skill(client),
            "6" => set_working_hours(client),
            "7" => deactivate(client),
            "8" => search_by_skill(client),
            "0" => return,
            _ => {
                println!("Unknown option.");
                Ok(())
            }
        };
        if let Err(error) = result {
            print_error(&error);
        }
    }
}

/// Adds a staff member to an active salon.
fn add_staff(client: &mut Client) -> Result<(), Error> {
    let name = read_text("Staff name:");
    let salon = read_text("Salon name:");
    let row = client.query_opt(
        "INSERT INTO staff (salon_id, name)
         SELECT salon_id, $1::text FROM salon WHERE lower(name) = lower($2) AND is_active
         RETURNING staff_id",
        &[&name, &salon],
    )?;
    match row {
        Some(row) => {
            let id: i32 = row.try_get(0)?;
            println!("Added with staff ID {id}.");
        }
        None => println!("There is no active salon with that name."),
    }
    Ok(())
}

/// Makes an active staff member a manager.
fn promote(client: &mut Client) -> Result<(), Error> {
    let id = read_number("Staff ID:");
    let is_senior = read_text("Senior manager? (y/n):") == "y";
    let count = client.execute(
        "INSERT INTO manager (staff_id, is_senior)
         SELECT staff_id, $2::boolean FROM staff WHERE staff_id = $1 AND is_active",
        &[&id, &is_senior],
    )?;
    report(count, "Promoted.", "No active staff member with that ID.");
    Ok(())
}

/// Removes the manager role. The database unassigns the direct reports.
fn demote(client: &mut Client) -> Result<(), Error> {
    let id = read_number("Staff ID of the manager:");
    let count = client.execute("DELETE FROM manager WHERE staff_id = $1", &[&id])?;
    report(count, "Demoted.", "No manager with that ID.");
    Ok(())
}

/// Sets who supervises a staff member. The database checks the rules.
fn assign_manager(client: &mut Client) -> Result<(), Error> {
    let id = read_number("Staff ID:");
    let manager_id = read_number("Manager's staff ID:");
    let count = client.execute(
        "UPDATE staff SET manager_id = $2 WHERE staff_id = $1 AND is_active",
        &[&id, &manager_id],
    )?;
    report(count, "Manager assigned.", "No active staff member with that ID.");
    Ok(())
}

/// Adds a treatment to the skills of a staff member.
fn assign_skill(client: &mut Client) -> Result<(), Error> {
    let id = read_number("Staff ID:");
    let treatment = read_text("Treatment name:");
    let count = client.execute(
        "INSERT INTO staff_skill (staff_id, treatment_id)
         SELECT s.staff_id, t.treatment_id FROM staff s, treatment t
         WHERE s.staff_id = $1 AND s.is_active AND lower(t.name) = lower($2) AND t.is_active",
        &[&id, &treatment],
    )?;
    report(count, "Skill assigned.", "Check the staff ID and treatment name.");
    Ok(())
}

/// Replaces the working hours of one weekday.
fn set_working_hours(client: &mut Client) -> Result<(), Error> {
    let id = read_number("Staff ID:");
    let weekday = read_number("Weekday (1 = Monday, 7 = Sunday):");
    println!("Slots are half hours: 18 = 09:00, 34 = 17:00.");
    let first = read_number("First working slot:");
    let end = read_number("Slot where work ends (same as first = day off):");

    let mut transaction = client.transaction()?;
    transaction.execute(
        "DELETE FROM working_hours WHERE staff_id = $1 AND weekday = $2",
        &[&id, &weekday],
    )?;
    transaction.execute(
        "INSERT INTO working_hours (staff_id, weekday, slot_index)
         SELECT staff_id, $2::integer, generate_series($3::integer, $4::integer - 1)
         FROM staff WHERE staff_id = $1 AND is_active",
        &[&id, &weekday, &first, &end],
    )?;
    transaction.commit()?;
    println!("Working hours saved.");
    Ok(())
}

/// Deactivates a staff member and cancels their future appointments.
fn deactivate(client: &mut Client) -> Result<(), Error> {
    let id = read_number("Staff ID:");
    let mut transaction = client.transaction()?;
    transaction.execute(
        "UPDATE appointment SET status = 'canceled'
         WHERE staff_id = $1 AND status = 'active'
         AND appointment_date + start_slot * interval '30 minutes' > LOCALTIMESTAMP",
        &[&id],
    )?;
    transaction.execute("DELETE FROM manager WHERE staff_id = $1", &[&id])?;
    let count = transaction.execute(
        "UPDATE staff SET is_active = false, manager_id = NULL
         WHERE staff_id = $1 AND is_active",
        &[&id],
    )?;
    transaction.commit()?;
    report(count, "Staff member deactivated.", "No active staff member with that ID.");
    Ok(())
}

/// Shows the active staff who can perform a treatment.
fn search_by_skill(client: &mut Client) -> Result<(), Error> {
    let treatment = read_text("Treatment name:");
    let rows = client.query(
        "SELECT s.name, sa.name, COALESCE(m.name, 'none'),
                COALESCE((SELECT string_agg(DISTINCT
                              (ARRAY['Mon','Tue','Wed','Thu','Fri','Sat','Sun'])[w.weekday], ', ')
                          FROM working_hours w WHERE w.staff_id = s.staff_id), 'none')
         FROM staff s
         JOIN salon sa ON sa.salon_id = s.salon_id
         JOIN staff_skill k ON k.staff_id = s.staff_id
         JOIN treatment t ON t.treatment_id = k.treatment_id
         LEFT JOIN staff m ON m.staff_id = s.manager_id
         WHERE s.is_active AND lower(t.name) = lower($1)
         ORDER BY s.name",
        &[&treatment],
    )?;
    for row in rows {
        let name: String = row.try_get(0)?;
        let salon: String = row.try_get(1)?;
        let manager: String = row.try_get(2)?;
        let days: String = row.try_get(3)?;
        println!("{name}, {salon}, manager: {manager}, works: {days}");
    }
    println!("End of list.");
    Ok(())
}

/// Prints a message depending on whether a row was changed.
fn report(count: u64, success: &str, failure: &str) {
    if count == 1 {
        println!("{success}");
    } else {
        println!("{failure}");
    }
}
