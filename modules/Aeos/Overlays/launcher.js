.pragma library

// Launcher entries that aren't apps: shell actions and run commands.

var actions = [
    {
        name: "Aeos settings",
        glyph: "",
        surface: "settings"
    },
    {
        name: "Notifications",
        glyph: "",
        surface: "notifications"
    },
    {
        name: "Power menu",
        glyph: "",
        surface: "power"
    },
    {
        name: "Lock",
        glyph: "",
        power: "lock"
    },
    {
        name: "Sleep",
        glyph: "",
        power: "sleep"
    },
    {
        name: "Hibernate",
        glyph: "",
        power: "hibernate"
    },
    {
        name: "Sign out",
        glyph: "",
        power: "signOut"
    },
    {
        name: "Restart",
        glyph: "",
        power: "restart"
    },
    {
        name: "Shut down",
        glyph: "",
        power: "shutdown"
    }
];

// Apps and the actions that have a word starting with the query, ignoring case. An action whose
// name starts with a query of 2 or more letters goes above the apps; the other matches go below
// them. An empty query lists apps only.
function entries(apps, query) {
    const needle = query.trim().toLowerCase();
    if (!needle)
        return apps;
    const matches = actions.filter(action => action.name.toLowerCase().split(" ").some(word => word.startsWith(needle)));
    const first = needle.length >= 2 ? matches.filter(action => action.name.toLowerCase().startsWith(needle)) : [];
    return first.concat(apps, matches.filter(action => !first.includes(action)));
}

// ">command" runs hidden; ">>command" runs in Windows Terminal. Returns null for anything else.
function parseRun(text) {
    if (text.startsWith(">>"))
        return {
            terminal: true,
            command: text.slice(2).trim()
        };
    if (text.startsWith(">"))
        return {
            terminal: false,
            command: text.slice(1).trim()
        };
    return null;
}
