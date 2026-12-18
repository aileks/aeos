.pragma library

/**
 * Settings > Keys: categories, search, and shortcut overrides. The agent lists every action with
 * its id, category, action, keys, and default.
 */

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

/** Whether every search word appears in the action or its shortcut, ignoring case. */
function matches(action, query) {
    const words = String(query).toLowerCase().split(/\s+/).filter(Boolean);
    const text = [action.action, action.name, action.keys, action.default, categoryName(action.category)].filter(Boolean).join(" ").toLowerCase();
    return words.every(word => text.includes(word));
}

/** Rows to show: a search covers every category, otherwise one category shows. */
function rows(actions, category, query) {
    if (String(query).trim())
        return actions.filter(action => matches(action, query));
    return actions.filter(action => action.category === category);
}

/**
 * Overrides with one action's shortcut set. Null turns the action off. A shortcut equal to the
 * default drops the override, so the action follows the modifier again.
 */
function withShortcut(bindings, action, keys) {
    const next = Object.assign({}, bindings);
    if (keys && keys === action.default)
        delete next[action.id];
    else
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
