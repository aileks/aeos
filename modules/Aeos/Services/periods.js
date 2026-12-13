.pragma library

var names = {
    focus: "Focus",
    shortBreak: "Short break",
    longBreak: "Long break"
};
function initial() {
    return {
        period: "focus",
        session: 1,
        task: "",
        deadline: 0,
        paused: 0,
        started: 0,
        elapsed: 0
    };
}
function valid(state) {
    if (!state || !Object.keys(names).includes(state.period) || typeof state.task !== "string")
        return false;
    if (!Number.isSafeInteger(state.session) || state.session < 1 || state.deadline && state.paused)
        return false;
    return [state.deadline, state.paused, state.started, state.elapsed].every(n => Number.isSafeInteger(n) && n >= 0);
}
function remaining(state, settings, now) {
    return state.deadline ? Math.max(0, state.deadline - now) : state.paused || settings[state.period] * 60000;
}
function advance(state, sessions) {
    const focus = state.period === "focus";
    const last = state.session >= sessions;
    return Object.assign({}, state, {
        period: focus ? (last ? "longBreak" : "shortBreak") : "focus",
        session: focus ? state.session : (state.period === "longBreak" || last ? 1 : state.session + 1),
        deadline: 0,
        paused: 0
    });
}
function expired(state, now) {
    return state.deadline > 0 && state.deadline <= now;
}
function elapsed(state, now) {
    return state.elapsed + (state.started ? Math.max(0, now - state.started) : 0);
}
function display(seconds) {
    return [Math.floor(seconds / 3600), Math.floor(seconds / 60) % 60, seconds % 60].map(n => String(n).padStart(2, "0")).join(":");
}
