.pragma library

// Date math for the clock popup. Dates are local unless a name says otherwise.

// The ISO 8601 week number: weeks start on Monday, and week 1 holds the year's first Thursday.
function isoWeek(date) {
    const day = new Date(Date.UTC(date.getFullYear(), date.getMonth(), date.getDate()));
    const weekday = day.getUTCDay() || 7;
    day.setUTCDate(day.getUTCDate() + 4 - weekday);
    const yearStart = Date.UTC(day.getUTCFullYear(), 0, 1);
    return Math.ceil(((day - yearStart) / 86400000 + 1) / 7);
}

// The rows of seven days that cover the month, starting on firstDay (0 is Sunday). Each row's
// week is the ISO week of its fourth day, which is exact for Monday rows and matches six of
// the seven days for Sunday rows.
function monthWeeks(year, month, firstDay) {
    const offset = (new Date(year, month, 1).getDay() - firstDay + 7) % 7;
    const length = new Date(year, month + 1, 0).getDate();
    const rows = [];
    for (let row = 0; row * 7 - offset < length; row++) {
        const days = [];
        for (let column = 0; column < 7; column++) {
            const date = new Date(year, month, 1 - offset + row * 7 + column);
            days.push({
                year: date.getFullYear(),
                month: date.getMonth(),
                day: date.getDate(),
                inMonth: date.getMonth() === month
            });
        }
        const middle = days[3];
        rows.push({
            week: isoWeek(new Date(middle.year, middle.month, middle.day)),
            days: days
        });
    }
    return rows;
}

// How much of the local day has passed, from 0 to 1. Uses the real day length, so days with a
// daylight saving change still end at 1.
function dayProgress(date) {
    const start = new Date(date.getFullYear(), date.getMonth(), date.getDate());
    const end = new Date(date.getFullYear(), date.getMonth(), date.getDate() + 1);
    return (date - start) / (end - start);
}

function greeting(hour, name) {
    const part = hour >= 5 && hour < 12 ? "morning" : hour >= 12 && hour < 18 ? "afternoon" : "evening";
    return "Good " + part + (name ? ", " + name : "");
}
