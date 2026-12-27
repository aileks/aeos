.pragma library
.import "settings.js" as Settings

var categories = [
    {
        id: "windows",
        name: "Windows"
    },
    {
        id: "workspaces",
        name: "Workspaces"
    },
    {
        id: "panels",
        name: "Aeos Panels"
    },
    {
        id: "apps",
        name: "Apps and Commands"
    }
];

function categoryName(id) {
    return categories.find(category => category.id === id)?.name ?? id;
}

function matches(action, query) {
    return Settings.matchesSearch(query, [action.action, action.name, action.keys, action.default, categoryName(action.category)]);
}

/** Rows to show: a search covers every category, otherwise one category shows. */
function rows(actions, category, query) {
    if (String(query).trim())
        return actions.filter(action => matches(action, query));
    return actions.filter(action => action.category === category);
}

/** Keys whose names in settings differ from what's printed on them. */
var printed = {
    Backslash: "\\",
    Comma: ",",
    Equals: "=",
    Minus: "-",
    Period: ".",
    Quote: "'",
    Semicolon: ";",
    Slash: "/"
};

/** Shortcuts in use as rows for a list, with a heading above each category. */
function overview(actions, extras, query) {
    const panelKeys = extras.map(extra => Object.assign({
            category: "panels"
        }, extra));
    const used = actions.filter(action => action.keys).concat(panelKeys).map(action => ({
                category: action.category,
                name: action.name ?? action.action,
                keys: action.keys.split("+").map(key => printed[key] ?? key),
                search: action.action + " " + action.keys
            }));
    let rows = [];
    for (const category of categories) {
        const found = used.filter(row => row.category === category.id && Settings.matchesSearch(query, [row.name, row.search, row.keys.join("+"), category.name]));
        if (found.length > 0)
            rows = rows.concat({
                heading: category.name
            }, found);
    }
    return rows;
}

/** Null disables a shortcut. Restoring the default lets it follow modifier changes. */
function withShortcut(bindings, action, keys) {
    if (keys && keys === action.default)
        return withoutOverride(bindings, action.id);
    const next = Object.assign({}, bindings);
    next[action.id] = keys || null;
    return next;
}

/** The action or optional key other than `id` that uses `keys`, if any. */
function usedBy(actions, keys, id) {
    if (!keys)
        return null;
    return actions.find(action => action.id !== id && action.keys === keys) ?? null;
}

function withoutOverride(bindings, id) {
    const next = Object.assign({}, bindings);
    delete next[id];
    return next;
}

/** The agent reports shell actions without names, so Settings adds them. */
function withNames(actions, shellActions) {
    return actions.map(action => {
        const shell = shellActions[action.id];
        return shell ? Object.assign({}, action, {
            name: shell.name
        }) : action;
    });
}
