# SalonTracker Documentation

## Changes

_Changes since the accepted requirements (what and why). Write "None" if nothing changed._

- TODO

## Database

### ER diagram

![ER diagram](er_diagram.png)

_TODO: add the ER diagram image (`docs/er_diagram.png`) and a short explanation if needed._

- **Manager** is an optional specialization of **Staff**. It is mapped as its own table `manager`, whose primary key `staff_id` is also a foreign key to `staff`. Manager-only attributes (`manager_start_date`, `bonus_cents`, `is_senior`) live only there.
- **Supervision** is a recursive relationship: `staff.manager_id` points to `manager.staff_id`.
- Time is split into 30-minute slots: `slot_index` 0–47 (slot 20 = 10:00–10:30). Weekdays are 1–7 (1 = Monday).
- Customers are not stored as accounts. Each appointment keeps anonymous stats only: age, gender, customer type.

### Integrity

Enforced in the database (`src/schema.sql`):

| Rule | How |
|---|---|
| Unique salon and treatment names (case-insensitive) | `UNIQUE INDEX` on `lower(name)` |
| Names, address, city not blank | `CHECK (btrim(...) <> '')` |
| Treatment category from a fixed list | `CHECK (category IN (...))` |
| Duration 1–4 slots, appointment fits inside one day | `CHECK` on `duration_slots`, `start_slot + duration_slots <= 48` |
| Price and bonus not negative | `CHECK (>= 0)` |
| Valid customer age, gender, type, appointment status | `CHECK` constraints on `appointment` |
| A skill is assigned only once per staff member | primary key `(staff_id, treatment_id)` |
| A working slot is stored only once | primary key `(staff_id, weekday, slot_index)` |
| No self-supervision | `CHECK (manager_id <> staff_id)` |
| Demoting a manager unassigns their direct reports | `ON DELETE SET NULL` on `staff.manager_id` |
| New staff only in an active salon, no salon transfers | trigger `validate_staff` |
| Supervisor active, a manager, and in the same salon | trigger `validate_staff` |
| No supervision cycles | trigger `validate_staff` (recursive CTE over the supervisors) |
| Senior manager has no supervisor, at most one per salon | triggers `validate_staff`, `validate_manager` |
| Only active staff can be managers | trigger `validate_manager` |

_TODO: add rules that are handled by the application (booking overlaps, future-only cancel, cascades when closing a salon...)._

## Application

### General structure

| File | Purpose |
|---|---|
| `main.rs` | Connects, initializes the DB, shows the main menu |
| `db.rs` | Connection constants, `initialize_db`, `print_error` |
| `input.rs` | Reading text and numbers from the user |
| `salon.rs` | Admin: salons |
| `treatments.rs` | Admin: treatments |
| `staff.rs` | Admin: staff, managers, skills, working hours |
| `appointments.rs` | Customer: free slots, booking, canceling |
| `analysis.rs` | Market researcher: the 4 reports |

**Startup:** `cargo run` → `db::connect()` → `db::initialize_db()`. If the database has no tables yet, `schema.sql` and `seed.sql` (embedded with `include_str!`) are run in one transaction. Then the main menu is shown.

**Error handling:** functions return `Result<(), postgres::Error>` and use `?` inside. The menu catches the error and shows it with `db::print_error`, so no error is left unhandled and there is no `unwrap`. All SQL uses `$1, $2, ...` parameters.

### Integrity

- **Deactivate staff** (`staff.rs`): one transaction cancels the person's future appointments, removes their manager role (the DB then unassigns their direct reports), and deactivates them. Either all steps happen or none.
- **Set working hours** (`staff.rs`): one transaction deletes the old hours of that weekday and inserts the new ones, so a half-saved schedule can't happen.
- **Assign manager, promote, assign skill** (`staff.rs`): the application only runs the SQL. The rules (same salon, no cycles, one senior manager, only active treatments) are checked by the database.

_TODO: closing a salon, booking and canceling appointments._

### Analysis reports

- **Top treatments:** `LEFT JOIN` from `treatment` to non-canceled appointments, so treatments with 0 bookings still appear in the "least popular" list. The filters are in the `ON` part for the same reason. Age groups are turned into an age range (`under_18` = 0–17, ..., `65_plus` = 66–120). "No filter" = ages 0–120 and empty text for gender and type.
- **Busiest hours:** every appointment is split into the slots it covers (`generate_series(start_slot, start_slot + duration_slots - 1)`). Fullness = booked slots ÷ working slots of the salon's active staff, counted over every day between the salon's first and last appointment.
- **Treatment combos:** the `appointment` table is joined with itself on the same date, age, gender and customer type. `a1.treatment_id < a2.treatment_id` counts every pair once and never pairs a treatment with itself.
- **Manager team workload:** a `WITH RECURSIVE` query collects all direct and indirect reports of each manager. Booked slots = sum of `duration_slots` of their active appointments in the period. Available = their working slots on every day of the period. The manager's own bookings are not counted, only their team's.

## User manual

Start the database with `docker compose up`, then the app with `cargo run`. Choose options by typing their number. `0` goes back.

## Teamwork

### Who did what

- **Benji:** _TODO_
- **Jovan:** _TODO_
- **Elza:** _TODO_
- **Stela:** analysis reports (`analysis.rs`), documentation

### Lessons learned

_TODO: per person and as a team: what took the most time, what we learned, what we would do differently._
