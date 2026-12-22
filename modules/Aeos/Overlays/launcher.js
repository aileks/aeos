.pragma library

var powerActions = [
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

var actions = [
    {
        name: "Central Command",
        glyph: "\ue80f",
        surface: "central"
    },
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
    }
].concat(powerActions);

/** For queries of two or more characters, actions whose names start with the query come first. */
function entries(apps, query) {
    const needle = query.trim().toLowerCase();
    if (!needle)
        return apps;
    const matches = actions.filter(action => (" " + action.name.toLowerCase()).includes(" " + needle));
    const first = needle.length >= 2 ? matches.filter(action => action.name.toLowerCase().startsWith(needle)) : [];
    return first.concat(apps, matches.filter(action => !first.includes(action)));
}

function canRunAsAdmin(entry) {
    if (entry?.id)
        return !!entry.actions?.some(action => action.id === "admin");
    return /\.lnk$/i.test(entry?.target ?? "");
}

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

/** Skip extra results that waku already lists by name. */
function extras(found, apps, query) {
    const words = query.trim().toLowerCase().split(/\s+/).filter(word => word);
    const listed = new Set(apps.map(app => app.name.toLowerCase()));
    return found.filter(entry => !listed.has(entry.name.toLowerCase()) && words.every(word => entry.name.toLowerCase().includes(word)));
}
