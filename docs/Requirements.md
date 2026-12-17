# SalonTracker

The proposed application aims to manage appointments across a small chain of beauty salons, allow customers to book available time slots, and derive market and operational statistics from booking history.

# Features

## Managing salons, treatments, and staff (Admin interactions)

### Salons

---

**Add salon**

The admin can register a new salon location with its name, address, and city.

- Two salons with the same name cannot exist.
- The address and city must be provided.
- A newly registered salon is active by default.

---

**Close salon**

A salon may permanently cease operation, which should be registered by the admin.

- A closed salon cannot be reopened.
- An already closed salon cannot be closed again.
- Closing a salon automatically cancels all of its future booked appointments.
- Closing a salon automatically deactivates all active staff members assigned to that salon (following the staff deactivation rules).

---

**List salons**

The admin can list all salons in a given city.

- For each listed salon, its name, address, and current status (active or closed) should be displayed.

---

### Treatments

---

**Add treatment**

The admin can register a new beauty treatment with its name, category, price, and duration.

- Two treatments with the same name cannot exist.
- The category must be selected from a predefined list (e.g., nails, hair, skin, massage).
- The duration is specified as a whole number of 30-minute time slots (from 1 to 4 slots).
- The price is given in EUR and is assumed to have no discounts or tips.
- A newly added treatment is active by default.

---

**Retire treatment**

The admin can retire a treatment that is no longer offered.

- A retired treatment cannot be reactivated, and an already retired treatment cannot be retired again.
- Retired treatments can no longer be selected for new appointments, while existing and past appointments remain stored for statistics.

---

**Search among treatments**

The admin can search for treatments by name.

- List all treatments whose name includes the provided string as a substring.
- For each listed treatment, its category, price in EUR, duration in slots, and status (active or retired) should be visible.

---

### Staff

---

**Add staff member**

The admin can register a new staff member and assign them to an active salon.

- Each staff member is assigned to exactly one salon.
- A staff member cannot be assigned to a closed salon.
- A newly registered staff member is active by default.

---

**Promote staff member to manager**

The admin can promote an active staff member to the specialized Manager role.

- Manager is an optional specialization
- Only active staff members who are not already managers can be promoted.
- An admin can also demote a manager back to a regular staff member; demoting removes their manager-specific attributes and unassigns any direct reports whose manager they were (setting their manager to unassigned).

---

**Assign manager to staff member**

The admin can assign a manager to supervise a staff member.

- Only an active manager can be assigned as a manager, and the supervised staff member must be active.
- Both the staff member and the assigned manager must belong to the same salon.
- Within a given salon, all managers (except the single senior manager of that salon) have at most one senior manager above them, and at most one person acts as the senior manager for that salon's managers.
- The supervision hierarchy must be acyclic: no staff member or manager may directly or indirectly supervise themselves.

---

**Assign skills**

The admin can assign treatments that a staff member is qualified to perform.

- Only active treatments can be newly assigned.
- The same skill cannot be assigned twice to the same staff member.

---

**Set working hours**

The admin can define the weekly working schedule for a staff member.

- Working hours are defined per weekday in whole 30-minute slots.
- All times are assumed to be in a single time zone with no daylight saving time.
- The application does not consider holidays, breaks, or one-off schedule changes.

---

**Deactivate staff member**

The admin can register when a staff member retires or leaves the company.

- A deactivated staff member cannot be reactivated, and an already deactivated staff member cannot be deactivated again.
- Deactivating a staff member automatically cancels all of their future booked appointments.
- Deactivating a staff member automatically sets their own assigned manager to unassigned.
- If the deactivated staff member was a manager, their manager-specific details are ended/removed and the manager assignment of any staff members they supervised is automatically set to unassigned.

---

**Search staff by skill**

The admin can search for active staff members who are qualified to perform a selected treatment.

- For each matching staff member, their name, assigned salon, direct manager (if any), and working days should be displayed.

---

## Appointments (Customer interactions)

---

**Search for free slots**

A customer can search for available appointment times by selecting a treatment, a salon, and a date range.

- Closed salons, retired treatments, and deactivated staff members are excluded from search results.
- Only staff members assigned to the selected salon who are qualified for the selected treatment are considered.
- A time slot is listed as available only if the entire duration of the treatment (1 to 4 consecutive slots) fits within the staff member's working hours for that weekday and does not overlap with any non-canceled appointment for that staff member.
- The list should show the staff member's name, the date, the starting time slot, and the treatment price in EUR.

---

**Book an appointment**

When a customer finds a suitable free time slot, they can book an appointment.

- Each appointment covers one treatment performed by one staff member starting at the chosen 30-minute slot.
- Upon successful booking, the system issues a unique booking reference/ID so the customer can identify and cancel the appointment later.
- The booking must be rejected if the salon is closed, the treatment is retired, the staff member is deactivated, the staff member lacks the required skill, the time falls outside working hours, or any required slot overlaps with an existing booked appointment for that staff member.
- Only anonymous statistical data is stored for market research purposes: the customer only provides their age, gender, and whether this is their first visit or they are a regular customer.

---

**Cancel an appointment**

A customer can cancel an existing appointment using its unique booking reference/ID.

- Only future appointments can be canceled.
- An already canceled appointment cannot be canceled again.
- Canceled appointments free up the staff member's time slots for new bookings, while remaining in the database for statistical records.

---

## Analysis (Market researcher interactions)

---

**Top treatments**

The analyst can list the top 5 most popular and top 5 least popular treatments based on non-canceled bookings.

- For each listed treatment, its name, category, and total number of bookings should be displayed.
- The analyst can filter the analysis by age group (defined as `under_18`, `18_25`, `26_35`, `36_50`, `51_65`, `65_plus`), gender, or customer type (first visit vs. regular).

---

**Busiest hours**

For a selected salon, the analyst can list the top 5 busiest 30-minute time slots across the schedule.

- For each time slot, display the total number of booked slots and the schedule fullness ratio (total booked slots divided by total available working slots for active staff in that time slot).

---

**Treatment combos**

The analyst can list pairs of treatments that are frequently booked together on the same day.

- A pair (Treatment A and Treatment B) is counted when a customer books both treatments on the same calendar date.
- Since customer accounts are not stored explicitly, two appointments are assumed to belong to the same person if their age, gender, and customer type (first visit vs. regular) match.
- Only the top 5 most frequent treatment pairs are listed, along with the number of times each pair occurred.

---

**Manager team workload**

For each manager, the analyst can inspect the booking activity and schedule fullness across their supervised hierarchy (both direct and indirect reports).

- Include both direct and indirect supervisees in the manager's reporting hierarchy, and display total booked slots and schedule fullness ratio for the chosen period (booked slots divided by total available working slots across those supervised staff in that period).
- The analyst can filter by salon or time period.
