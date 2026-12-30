use crate::db::print_error;
use crate::input::{read_number, read_text};
use postgres::{Client, Error};

/// The filter the analyst picks for "Top treatments".
/// Empty text means "no filter" for gender and customer type.
struct TreatmentFilter {
    min_age: i32,
    max_age: i32,
    gender: String,
    customer_type: String,
}

const MOST_POPULAR_SQL: &str = "
    SELECT t.name, t.category, COUNT(a.booking_id) AS bookings
    FROM treatment t
    LEFT JOIN appointment a
        ON a.treatment_id = t.treatment_id
        AND a.status = 'active'
        AND a.customer_age BETWEEN $1 AND $2
        AND ($3 = '' OR a.customer_gender = $3)
        AND ($4 = '' OR a.customer_type = $4)
    GROUP BY t.treatment_id, t.name, t.category
    ORDER BY bookings DESC, t.name
    LIMIT 5";

const LEAST_POPULAR_SQL: &str = "
    SELECT t.name, t.category, COUNT(a.booking_id) AS bookings
    FROM treatment t
    LEFT JOIN appointment a
        ON a.treatment_id = t.treatment_id
        AND a.status = 'active'
        AND a.customer_age BETWEEN $1 AND $2
        AND ($3 = '' OR a.customer_gender = $3)
        AND ($4 = '' OR a.customer_type = $4)
    GROUP BY t.treatment_id, t.name, t.category
    ORDER BY bookings ASC, t.name
    LIMIT 5";

const BUSIEST_HOURS_SQL: &str = "
    WITH days AS (
        SELECT generate_series(MIN(a.appointment_date), MAX(a.appointment_date),
                               interval '1 day')::date AS day
        FROM appointment a
        JOIN staff s ON s.staff_id = a.staff_id
        WHERE s.salon_id = $1
    ),
    booked AS (
        SELECT g.slot, COUNT(*) AS booked_slots
        FROM appointment a
        JOIN staff s ON s.staff_id = a.staff_id
        CROSS JOIN generate_series(a.start_slot, a.start_slot + a.duration_slots - 1) AS g(slot)
        WHERE s.salon_id = $1 AND a.status = 'active'
        GROUP BY g.slot
    ),
    available AS (
        SELECT w.slot_index AS slot, COUNT(*) AS available_slots
        FROM days d
        JOIN working_hours w ON w.weekday = EXTRACT(ISODOW FROM d.day)
        JOIN staff s ON s.staff_id = w.staff_id
        WHERE s.salon_id = $1 AND s.is_active
        GROUP BY w.slot_index
    )
    SELECT b.slot, b.booked_slots, COALESCE(av.available_slots, 0)
    FROM booked b
    LEFT JOIN available av ON av.slot = b.slot
    ORDER BY b.booked_slots DESC, b.slot
    LIMIT 5";

const TREATMENT_COMBOS_SQL: &str = "
    SELECT t1.name, t2.name, COUNT(*) AS times
    FROM appointment a1
    JOIN appointment a2
        ON a1.appointment_date = a2.appointment_date
        AND a1.customer_age = a2.customer_age
        AND a1.customer_gender = a2.customer_gender
        AND a1.customer_type = a2.customer_type
        AND a1.treatment_id < a2.treatment_id
    JOIN treatment t1 ON t1.treatment_id = a1.treatment_id
    JOIN treatment t2 ON t2.treatment_id = a2.treatment_id
    WHERE a1.status = 'active' AND a2.status = 'active'
    GROUP BY t1.name, t2.name
    ORDER BY times DESC, t1.name, t2.name
    LIMIT 5";

const TEAM_WORKLOAD_SQL: &str = "
    WITH RECURSIVE team(manager_id, staff_id) AS (
        SELECT m.staff_id, s.staff_id
        FROM manager m
        JOIN staff s ON s.manager_id = m.staff_id
        UNION
        SELECT t.manager_id, s.staff_id
        FROM team t
        JOIN staff s ON s.manager_id = t.staff_id
    ),
    days AS (
        SELECT generate_series($2::text::date, $3::text::date, interval '1 day')::date AS day
    ),
    booked AS (
        SELECT t.manager_id, SUM(a.duration_slots) AS booked_slots
        FROM team t
        JOIN appointment a ON a.staff_id = t.staff_id
        WHERE a.status = 'active'
            AND a.appointment_date BETWEEN $2::text::date AND $3::text::date
        GROUP BY t.manager_id
    ),
    available AS (
        SELECT t.manager_id, COUNT(*) AS available_slots
        FROM team t
        JOIN staff s ON s.staff_id = t.staff_id AND s.is_active
        JOIN working_hours w ON w.staff_id = t.staff_id
        JOIN days d ON EXTRACT(ISODOW FROM d.day) = w.weekday
        GROUP BY t.manager_id
    )
    SELECT ms.name, sa.name, COALESCE(b.booked_slots, 0), COALESCE(av.available_slots, 0)
    FROM manager m
    JOIN staff ms ON ms.staff_id = m.staff_id
    JOIN salon sa ON sa.salon_id = ms.salon_id
    LEFT JOIN booked b ON b.manager_id = m.staff_id
    LEFT JOIN available av ON av.manager_id = m.staff_id
    WHERE $1 = 0 OR ms.salon_id = $1
    ORDER BY sa.name, ms.name";

pub fn show_menu(client: &mut Client) {
    loop {
        println!();
        println!("--- Analysis ---");
        println!("1. Top treatments");
        println!("2. Busiest hours");
        println!("3. Treatment combos");
        println!("4. Manager team workload");
        println!("0. Back");

        let choice = read_text("Choose an option:");
        let result = match choice.as_str() {
            "1" => top_treatments(client),
            "2" => busiest_hours(client),
            "3" => treatment_combos(client),
            "4" => team_workload(client),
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

/// Shows the 5 most and 5 least booked treatments, with an optional filter.
fn top_treatments(client: &mut Client) -> Result<(), Error> {
    let filter = read_treatment_filter();
    println!();
    println!("Most popular:");
    print_treatment_list(client, MOST_POPULAR_SQL, &filter)?;
    println!();
    println!("Least popular:");
    print_treatment_list(client, LEAST_POPULAR_SQL, &filter)?;
    Ok(())
}

/// Asks which filter to use and builds a TreatmentFilter from the answer.
fn read_treatment_filter() -> TreatmentFilter {
    let mut filter = TreatmentFilter {
        min_age: 0,
        max_age: 120,
        gender: String::new(),
        customer_type: String::new(),
    };
    println!("Filter by: 1. nothing  2. age group  3. gender  4. customer type");
    match read_text("Choose a filter:").as_str() {
        "2" => (filter.min_age, filter.max_age) = read_age_group(),
        "3" => filter.gender = read_text("Gender (female, male, other, unspecified):"),
        "4" => filter.customer_type = read_text("Customer type (first_visit, regular):"),
        _ => println!("No filter."),
    }
    filter
}

/// Turns an age group name into the lowest and highest age in it.
fn read_age_group() -> (i32, i32) {
    loop {
        let group = read_text("Age group (under_18, 18_25, 26_35, 36_50, 51_65, 65_plus):");
        match group.as_str() {
            "under_18" => return (0, 17),
            "18_25" => return (18, 25),
            "26_35" => return (26, 35),
            "36_50" => return (36, 50),
            "51_65" => return (51, 65),
            "65_plus" => return (66, 120),
            _ => println!("Unknown age group, try again."),
        }
    }
}

/// Runs one of the two treatment queries and prints its rows.
fn print_treatment_list(
    client: &mut Client,
    sql: &str,
    filter: &TreatmentFilter,
) -> Result<(), Error> {
    let rows = client.query(
        sql,
        &[
            &filter.min_age,
            &filter.max_age,
            &filter.gender,
            &filter.customer_type,
        ],
    )?;
    for row in rows {
        let name: String = row.try_get(0)?;
        let category: String = row.try_get(1)?;
        let bookings: i64 = row.try_get(2)?;
        println!("{name:<20} {category:<10} {bookings} bookings");
    }
    Ok(())
}

/// Shows the 5 busiest half-hours of one salon and how full they are.
fn busiest_hours(client: &mut Client) -> Result<(), Error> {
    let salon_id = read_number("Salon ID:");
    let rows = client.query(BUSIEST_HOURS_SQL, &[&salon_id])?;
    if rows.is_empty() {
        println!("No bookings found for this salon.");
    }
    for row in rows {
        let slot: i32 = row.try_get(0)?;
        let booked: i64 = row.try_get(1)?;
        let available: i64 = row.try_get(2)?;
        let time = slot_to_time(slot);
        let ratio = fullness_ratio(booked, available);
        println!("{time}  {booked} booked slots  fullness {ratio}");
    }
    Ok(())
}

/// Shows the 5 treatment pairs most often booked on the same day by the same profile.
fn treatment_combos(client: &mut Client) -> Result<(), Error> {
    let rows = client.query(TREATMENT_COMBOS_SQL, &[])?;
    if rows.is_empty() {
        println!("No treatment combos found.");
    }
    for row in rows {
        let first: String = row.try_get(0)?;
        let second: String = row.try_get(1)?;
        let times: i64 = row.try_get(2)?;
        println!("{first} + {second}: {times} times");
    }
    Ok(())
}

/// Shows booked slots and fullness for every manager's whole team in a period.
fn team_workload(client: &mut Client) -> Result<(), Error> {
    let salon_id = read_number("Salon ID (0 = all salons):");
    let from = read_text("From date (YYYY-MM-DD):");
    let to = read_text("To date (YYYY-MM-DD):");
    let rows = client.query(TEAM_WORKLOAD_SQL, &[&salon_id, &from, &to])?;
    if rows.is_empty() {
        println!("No managers found.");
    }
    for row in rows {
        let manager: String = row.try_get(0)?;
        let salon: String = row.try_get(1)?;
        let booked: i64 = row.try_get(2)?;
        let available: i64 = row.try_get(3)?;
        let ratio = fullness_ratio(booked, available);
        println!("{manager:<15} {salon:<15} {booked} booked slots  fullness {ratio}");
    }
    Ok(())
}

/// Turns a slot number (0-47) into a time like "10:00-10:30".
fn slot_to_time(slot: i32) -> String {
    let start = slot * 30;
    let end = start + 30;
    format!(
        "{:02}:{:02}-{:02}:{:02}",
        start / 60,
        start % 60,
        end / 60 % 24,
        end % 60
    )
}

/// Booked divided by available, as a percentage. Shows "-" if nobody works then.
fn fullness_ratio(booked: i64, available: i64) -> String {
    if available == 0 {
        return String::from("-");
    }
    let percent = booked as f64 / available as f64 * 100.0;
    format!("{percent:.1}%")
}
