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
