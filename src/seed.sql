-- 1. Salons (IDs 1 to 4)
INSERT INTO salon (name, address, city) VALUES
    ('Curl Up & Dye', 'Hauptplatz 12', 'Wiener Neustadt'),       -- 1
    ('Shear Madness', 'Wiener Straße 45', 'Wiener Neustadt'),    -- 2
    ('Hair Force One', 'Mariahilfer Straße 8', 'Vienna'),        -- 3
    ('Nailed It', 'Neunkirchner Straße 30', 'Wiener Neustadt');  -- 4, closed later


-- 2. Treatments (IDs 1 to 10)
INSERT INTO treatment (name, category, price_cents, duration_slots) VALUES
    ('Classic haircut', 'hair', 2500, 2),        -- 1
    ('Hair colouring', 'hair', 7550, 4),         -- 2
    ('Blow-dry', 'hair', 1800, 1),               -- 3
    ('Manicure', 'nails', 2000, 2),              -- 4
    ('Gel nails', 'nails', 3500, 3),             -- 5
    ('Fish pedicure', 'nails', 2990, 2),         -- 6, retired in step 8
    ('Facial cleansing', 'skin', 4500, 3),       -- 7
    ('Eyebrow shaping', 'skin', 1250, 1),        -- 8
    ('Back massage', 'massage', 3000, 2),        -- 9
    ('Hot stone massage', 'massage', 6000, 4);   -- 10


-- 3. Staff (IDs 1 to 12)
INSERT INTO staff (salon_id, name) VALUES
    (1, 'Anna Smith'),       -- 1
    (1, 'Ben Carter'),       -- 2
    (1, 'Chloe Brown'),      -- 3
    (1, 'David Miller'),     -- 4
    (2, 'Emma Wilson'),      -- 5
    (2, 'Fiona Clark'),      -- 6
    (2, 'George Baker'),     -- 7, deactivated in step 8
    (3, 'Hannah Moore'),     -- 8
    (3, 'Isaac Turner'),     -- 9
    (3, 'Julia Evans'),      -- 10
    (4, 'Kate Parker'),      -- 11, deactivated in step 8
    (4, 'Liam Foster');      -- 12, deactivated in step 8

-- 4. Managers, then who supervises whom
INSERT INTO manager (staff_id, manager_start_date, bonus_cents, is_senior) VALUES
    (1, '2022-03-01', 50000, true),
    (2, '2024-09-01', 20000, false),
    (5, '2023-01-15', 45000, true),
    (8, '2025-06-01', 25000, false);

UPDATE staff SET manager_id = 1 WHERE staff_id = 2;
UPDATE staff SET manager_id = 2 WHERE staff_id IN (3, 4);
UPDATE staff SET manager_id = 5 WHERE staff_id = 6;
UPDATE staff SET manager_id = 8 WHERE staff_id = 9;

-- 5. Skills (staff_id, treatment_id)
INSERT INTO staff_skill (staff_id, treatment_id) VALUES
    (1, 1), (1, 2), (1, 3),
    (2, 1), (2, 3),
    (3, 4), (3, 5), (3, 6),
    (4, 7), (4, 8), (4, 9), (4, 10),
    (5, 1), (5, 2), (5, 3),
    (6, 4), (6, 5), (6, 8),
    (7, 9),
    (8, 1), (8, 2), (8, 3),
    (9, 9), (9, 10),
    (10, 4), (10, 7), (10, 8),
    (11, 4), (11, 6),
    (12, 1), (12, 3);

-- 6. Working hours: one shift per person, turned into one row per slot
INSERT INTO working_hours (staff_id, weekday, slot_index)
SELECT shift.staff_id, day.weekday, slot.slot_index
FROM (VALUES
    -- staff_id, first_day, last_day, first_slot, last_slot
    (1, 1, 5, 18, 33),    -- Monday to Friday, 9:00 to 17:00
    (2, 2, 6, 20, 35),    -- Tuesday to Saturday, 10:00 to 18:00
    (3, 1, 5, 18, 33),
    (4, 1, 5, 20, 35),
    (5, 1, 5, 18, 33),
    (6, 1, 5, 24, 39),    -- Monday to Friday, 12:00 to 20:00
    (7, 1, 5, 18, 33),
    (8, 1, 5, 18, 33),
    (9, 3, 6, 20, 35),    -- Wednesday to Saturday, 10:00 to 18:00
    (10, 1, 5, 18, 33),
    (11, 1, 5, 18, 33),
    (12, 1, 5, 18, 33)
) AS shift (staff_id, first_day, last_day, first_slot, last_slot)
CROSS JOIN generate_series(1, 7) AS day (weekday)
CROSS JOIN generate_series(0, 47) AS slot (slot_index)
WHERE day.weekday BETWEEN shift.first_day AND shift.last_day
  AND slot.slot_index BETWEEN shift.first_slot AND shift.last_slot;

-- 7. Appointments
INSERT INTO appointment (staff_id, treatment_id, appointment_date, start_slot,
                         duration_slots, status, customer_age, customer_gender, customer_type)
SELECT a.staff_id, a.treatment_id,
       date_trunc('week', CURRENT_DATE)::date + a.week * 7 + a.weekday - 1,
       a.start_slot, t.duration_slots, a.status, a.age, a.gender, a.customer_type
FROM (VALUES
    -- week, weekday, staff_id, treatment_id, start_slot, status, age, gender, customer_type
    -- 4 weeks ago
    (-4, 1, 1, 1, 18, 'active', 34, 'female', 'regular'),
    (-4, 1, 1, 3, 20, 'active', 34, 'female', 'regular'),
    (-4, 1, 4, 8, 24, 'active', 27, 'female', 'regular'),
    (-4, 2, 2, 1, 20, 'active', 18, 'male', 'regular'),
    (-4, 2, 11, 6, 22, 'active', 32, 'male', 'first_visit'),
    (-4, 3, 7, 9, 18, 'active', 60, 'male', 'regular'),
    (-4, 3, 5, 2, 22, 'active', 45, 'female', 'regular'),
    (-4, 3, 5, 3, 26, 'active', 45, 'female', 'regular'),
    (-4, 4, 11, 4, 18, 'active', 50, 'female', 'regular'),
    (-4, 5, 12, 1, 20, 'active', 70, 'male', 'regular'),
    -- 3 weeks ago
    (-3, 1, 6, 4, 24, 'active', 22, 'female', 'first_visit'),
    (-3, 1, 6, 8, 26, 'active', 22, 'female', 'first_visit'),
    (-3, 2, 10, 7, 20, 'active', 58, 'male', 'first_visit'),
    (-3, 2, 2, 1, 22, 'active', 17, 'male', 'first_visit'),
    (-3, 2, 2, 3, 24, 'active', 17, 'male', 'first_visit'),
    (-3, 3, 3, 5, 24, 'active', 24, 'female', 'regular'),
    (-3, 3, 5, 1, 30, 'active', 8, 'male', 'first_visit'),
    (-3, 4, 8, 2, 18, 'active', 29, 'female', 'regular'),
    (-3, 4, 8, 3, 22, 'active', 29, 'female', 'regular'),
    (-3, 4, 3, 6, 28, 'active', 41, 'male', 'first_visit'),
    (-3, 5, 3, 4, 20, 'active', 33, 'female', 'first_visit'),
    -- 2 weeks ago
    (-2, 1, 12, 3, 24, 'active', 55, 'female', 'regular'),
    (-2, 2, 1, 2, 18, 'active', 38, 'female', 'regular'),
    (-2, 2, 10, 4, 18, 'active', 19, 'other', 'regular'),
    (-2, 2, 10, 8, 20, 'active', 19, 'other', 'regular'),
    (-2, 3, 5, 1, 18, 'active', 25, 'female', 'regular'),
    (-2, 3, 5, 3, 20, 'active', 25, 'female', 'regular'),
    (-2, 4, 3, 4, 18, 'active', 40, 'female', 'regular'),
    (-2, 4, 4, 7, 20, 'active', 40, 'female', 'regular'),
    (-2, 4, 6, 5, 30, 'active', 30, 'female', 'regular'),
    (-2, 5, 8, 1, 32, 'active', 66, 'male', 'regular'),
    -- last week
    (-1, 1, 1, 2, 24, 'active', 52, 'female', 'regular'),
    (-1, 1, 1, 3, 28, 'active', 52, 'female', 'regular'),
    (-1, 2, 5, 2, 24, 'active', 23, 'other', 'first_visit'),
    (-1, 3, 3, 5, 18, 'active', 48, 'unspecified', 'regular'),
    (-1, 3, 4, 9, 22, 'active', 48, 'unspecified', 'regular'),
    (-1, 4, 8, 1, 26, 'active', 51, 'female', 'regular'),
    (-1, 4, 8, 3, 28, 'active', 51, 'female', 'regular'),
    (-1, 5, 10, 8, 22, 'active', 20, 'female', 'first_visit'),
    (-1, 5, 9, 10, 24, 'canceled', 20, 'female', 'first_visit'),
    (-1, 6, 2, 1, 28, 'active', 35, 'male', 'first_visit'),
    -- next week
    (1, 1, 4, 8, 20, 'active', 65, 'female', 'regular'),
    (1, 1, 7, 9, 22, 'canceled', 53, 'male', 'regular'),
    (1, 2, 3, 5, 18, 'active', 21, 'female', 'first_visit'),
    (1, 2, 1, 1, 20, 'canceled', 57, 'male', 'regular'),
    (1, 2, 1, 1, 20, 'active', 36, 'female', 'first_visit'),
    (1, 2, 1, 3, 22, 'active', 36, 'female', 'first_visit'),
    (1, 3, 5, 2, 18, 'active', 62, 'female', 'regular'),
    (1, 3, 5, 3, 22, 'active', 62, 'female', 'regular'),
    (1, 3, 11, 4, 20, 'canceled', 39, 'female', 'regular'),
    (1, 4, 6, 4, 37, 'active', 26, 'female', 'regular'),
    (1, 4, 6, 8, 39, 'active', 26, 'female', 'regular'),
    (1, 5, 4, 7, 28, 'active', 42, 'female', 'regular'),
    -- in 2 weeks
    (2, 1, 10, 4, 24, 'active', 31, 'female', 'first_visit'),
    (2, 1, 10, 7, 26, 'active', 31, 'female', 'first_visit'),
    (2, 2, 1, 1, 18, 'active', 28, 'male', 'regular'),
    (2, 2, 2, 3, 30, 'canceled', 46, 'other', 'regular'),
    (2, 3, 6, 4, 26, 'active', 16, 'female', 'regular'),
    (2, 4, 8, 2, 20, 'active', 44, 'female', 'regular'),
    (2, 5, 6, 5, 24, 'active', 37, 'female', 'regular'),
    (2, 6, 9, 9, 20, 'active', 47, 'male', 'regular')
) AS a (week, weekday, staff_id, treatment_id, start_slot, status, age, gender, customer_type)
JOIN treatment t ON t.treatment_id = a.treatment_id
ORDER BY a.week, a.weekday, a.start_slot, a.staff_id;

-- 8. Close, retire and deactivate (must stay last)
UPDATE treatment SET is_active = false WHERE treatment_id = 6;
UPDATE staff SET is_active = false WHERE staff_id IN (7, 11, 12);
UPDATE salon SET is_active = false WHERE salon_id = 4;