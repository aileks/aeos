.pragma library
.import QtQml 2.15 as Qml

function date(value, locale, format, style) {
    return value.toLocaleDateString(locale, format === "auto" ? locale.dateFormat(style) : format);
}
function timePattern(locale, format) {
    return format === "auto" ? locale.timeFormat(Qml.Locale.ShortFormat) : format;
}
function wallTime(value, locale, pattern) {
    if (!value)
        return "";
    const [hour, minute] = value.split(":").map(Number);
    return new Date(2000, 0, 1, hour, minute).toLocaleTimeString(locale, pattern);
}
function parseTime(input, locale, pattern) {
    const value = input.trim();
    if (!value)
        return "";
    const parsed = Date.fromLocaleTimeString(locale, value, pattern);
    if (isFinite(parsed.getTime()))
        return Qt.formatTime(parsed, "HH:mm");
    // Also accept plain 24-hour input and English AM/PM on any keyboard.
    const match = /^(\d{1,2}):([0-5]\d)\s*(am|pm)?$/i.exec(value);
    if (!match)
        return null;
    let hour = Number(match[1]);
    if (match[3]) {
        if (hour < 1 || hour > 12)
            return null;
        hour = hour % 12 + (match[3].toLowerCase() === "pm" ? 12 : 0);
    }
    return hour < 24 ? String(hour).padStart(2, "0") + ":" + match[2] : null;
}
function notificationDate(stamp, locale, format) {
    // waku supplies "d MMM" without a year. Use a leap year to parse February 29.
    const day = Date.fromLocaleString(Qt.locale("C"), stamp + " 2000 12:00", "d MMM yyyy HH:mm");
    if (!isFinite(day.getTime()))
        return stamp;
    const pattern = format === "auto" ? locale.dateFormat(Qml.Locale.ShortFormat) : format;
    const monthDay = pattern.replace(/^y+[^Md]*|[^Md]*y+[^Md]*$/g, "");
    return day.toLocaleDateString(locale, monthDay);
}
