.pragma library

function dateKey(date) {
    return [date.getFullYear(), String(date.getMonth() + 1).padStart(2, "0"), String(date.getDate()).padStart(2, "0")].join("-");
}
function validDate(key) {
    return /^\d{4}-\d{2}-\d{2}$/.test(key) && dateKey(new Date(key + "T12:00:00")) === key;
}
function validTask(task, isDate = validDate) {
    if (!task || typeof task.id !== "string" || !task.id || typeof task.title !== "string" || !task.title.trim())
        return false;
    if (typeof task.done !== "boolean" || !["", "Low", "Normal", "High"].includes(task.priority))
        return false;
    if (typeof task.date !== "string" || typeof task.time !== "string")
        return false;
    if (!task.date)
        return !task.time;
    return isDate(task.date) && (!task.time || /^([01]\d|2[0-3]):[0-5]\d$/.test(task.time));
}
function validTasks(tasks) {
    // Checking a date is slow, and tasks often share one.
    const dates = new Map();
    const isDate = key => {
        if (!dates.has(key))
            dates.set(key, validDate(key));
        return dates.get(key);
    };
    return Array.isArray(tasks) && tasks.every(task => validTask(task, isDate)) && new Set(tasks.map(task => task.id)).size === tasks.length;
}
function visibleTasks(tasks, filter) {
    const ranks = ["High", "Normal", "", "Low"];
    const rows = tasks.filter(task => filter === "All" || (filter === "Done") === task.done).map(task => ({
                task,
                done: Number(task.done),
                due: (task.date || "~") + (task.time || "24:00"),
                rank: ranks.indexOf(task.priority)
            }));
    rows.sort((a, b) => a.done - b.done || (a.due < b.due ? -1 : a.due > b.due ? 1 : a.rank - b.rank));
    return rows.map(row => row.task);
}
function dayTasks(tasks, day) {
    return visibleTasks(tasks.filter(task => task.date === day), "All");
}
function taskDates(tasks) {
    return new Set(tasks.map(task => task.date).filter(Boolean));
}
function validNotes(notes) {
    return notes !== null && typeof notes === "object" && !Array.isArray(notes) && Object.keys(notes).every(key => validDate(key) && typeof notes[key] === "string");
}
