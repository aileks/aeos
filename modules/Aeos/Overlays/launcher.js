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

/**
 * Apps and actions with a word starting with the query, ignoring case. An action whose name starts
 * with a query of 2 or more letters goes above the apps. Other matches go below. An empty query
 * lists apps only.
 */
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

/**
 * Entries Aeos finds outside waku's app list (Steam games and missed Start Menu apps) whose name
 * has every query word, ignoring case, minus ones an app of the same name covers. An empty query
 * lists them all.
 */
function extras(found, apps, query) {
    const words = query.trim().toLowerCase().split(/\s+/).filter(word => word);
    const listed = apps.map(app => app.name.toLowerCase());
    return found.filter(entry => !listed.includes(entry.name.toLowerCase()) && words.every(word => entry.name.toLowerCase().includes(word)));
}
