//! The days banks do not settle on in Brazil: weekends and the national banking holidays,
//! Carnival and Corpus Christi included. No state or city holiday.

use muninn_core::calendar::CalendarDate;

/// The holidays on the same day every year, as month and day.
const FIXED: [(u8, u8); 8] = [
    (1, 1),
    (4, 21),
    (5, 1),
    (9, 7),
    (10, 12),
    (11, 2),
    (11, 15),
    (12, 25),
];

/// Black Consciousness Day is national from this year on.
const CONSCIOUSNESS_SINCE: u16 = 2024;

/// Carnival Monday and Tuesday, Good Friday and Corpus Christi, in days from Easter Sunday.
const FROM_EASTER: [i32; 4] = [-48, -47, -2, 60];

/// The two numbers Easter is found from: the epact and the days to the Sunday after.
#[derive(Clone, Copy)]
struct Golden(u32);

#[derive(Clone, Copy)]
struct Epact(u32);

#[derive(Clone, Copy)]
struct Moon {
    golden: Golden,
    epact: Epact,
}

const fn moon(year: u32) -> Moon {
    let (golden, century) = (year % 19, year / 100);
    let skipped = century.wrapping_add(8) / 25;
    let drift = century.wrapping_sub(skipped).wrapping_add(1) / 3;
    let epact = golden
        .wrapping_mul(19)
        .wrapping_add(century)
        .wrapping_sub(century / 4)
        .wrapping_sub(drift)
        .wrapping_add(15)
        % 30;
    Moon {
        golden: Golden(golden),
        epact: Epact(epact),
    }
}

const fn to_sunday(year: u32, epact: u32) -> u32 {
    let (century, rest) = (year / 100, year % 100);
    let leaps = (century % 4).wrapping_add(rest / 4);
    let base = leaps.wrapping_mul(2).wrapping_add(32);
    base.wrapping_sub(epact).wrapping_sub(rest % 4) % 7
}

/// Easter Sunday of the Gregorian calendar (the anonymous algorithm).
fn easter(year: u16) -> Option<CalendarDate> {
    let year_number = u32::from(year);
    let found = moon(year_number);
    let (Golden(golden), Epact(epact)) = (found.golden, found.epact);
    let weekday = to_sunday(year_number, epact);
    let late = golden.wrapping_add(epact.wrapping_mul(11));
    let late = late.wrapping_add(weekday.wrapping_mul(22)) / 451;
    let day = epact.wrapping_add(weekday).wrapping_add(114);
    let day = day.wrapping_sub(late.wrapping_mul(7));
    let month = u8::try_from(day / 31).ok()?;
    CalendarDate::new(year, month, u8::try_from((day % 31).wrapping_add(1)).ok()?).ok()
}

fn is_holiday(date: CalendarDate) -> bool {
    let day = (date.month(), date.day());
    let consciousness = day == (11, 20) && date.year() >= CONSCIOUSNESS_SINCE;
    let moving = easter(date.year()).is_some_and(|easter| {
        let mut offsets = FROM_EASTER.into_iter();
        offsets.any(|offset| easter.add_days(offset) == Some(date))
    });
    FIXED.contains(&day) || consciousness || moving
}

/// Whether banks settle on `date`.
#[must_use]
pub fn is_business_day(date: CalendarDate) -> bool {
    !date.is_weekend() && !is_holiday(date)
}

/// `date`, or the first business day after it.
#[must_use]
pub fn next_business_day(date: CalendarDate) -> CalendarDate {
    let mut days = std::iter::successors(Some(date), |day| day.add_days(1));
    days.find(|day| is_business_day(*day)).unwrap_or(date)
}
