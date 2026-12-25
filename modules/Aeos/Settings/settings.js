.pragma library
.import "../Bar/layouts.js" as Layouts
.import "../Theme/themes.js" as Themes

/** The bar shows ids missing here as nothing. */
var widgetNames = {
    central: "Central Command",
    launcher: "Launcher",
    workspaces: "Workspaces",
    apps: "Running apps",
    tray: "Tray",
    volume: "Volume",
    network: "Network",
    bluetooth: "Bluetooth",
    battery: "Battery",
    quick: "Quick settings",
    clock: "Clock",
    notifications: "Notifications",
    power: "Power",
    media: "Media",
    title: "Window title",
    cpu: "CPU",
    memory: "Memory",
    tiler: "Tiler layout",
    tasks: "Tasks",
    weather: "Weather"
};

var cardNames = {
    weather: "Weather",
    agenda: "Up next",
    profile: "Profile",
    clock: "Clock",
    media: "Media",
    levels: "Audio and display",
    usage: "Resource usage",
    system: "System",
    shortcuts: "Shortcuts"
};

/** The list with id moved before beforeId, or to the end when beforeId isn't in it. */
function moveBefore(list, id, beforeId) {
    if (beforeId === id)
        return list.slice();
    const next = list.filter(other => other !== id);
    const at = next.indexOf(beforeId);
    next.splice(at < 0 ? next.length : at, 0, id);
    return next;
}

/** Group is "shown" or "hidden". A hidden card keeps its place. */
function moveCard(dashboard, id, group, beforeId) {
    if (group === "hidden")
        return {
            cards: dashboard.cards,
            hidden: dashboard.hidden.includes(id) ? dashboard.hidden : dashboard.hidden.concat([id])
        };
    return {
        cards: moveBefore(dashboard.cards, id, beforeId),
        hidden: dashboard.hidden.filter(other => other !== id)
    };
}

function localImage(path) {
    return typeof path === "string" && /^[a-z]:[\\/][^:\x00-\x1f]+\.(png|jpe?g|bmp|webp)$/i.test(path);
}
function validShortcut(entry) {
    if (!isObject(entry) || typeof entry.name !== "string" || !entry.name.trim() || typeof entry.target !== "string")
        return false;
    if (entry.kind === "app")
        return entry.target.length > 0;
    return entry.kind === "link" && /^https?:\/\/[^\s/]+\S*$/i.test(entry.target);
}

var dateFormats = ["auto", "yyyy-MM-dd", "MM/dd/yyyy", "dd/MM/yyyy", "dd.MM.yyyy", "d MMM yyyy", "MMM d, yyyy"];
var timeFormats = ["auto", "h:mm AP", "HH:mm"];
/** Auto is the channel of the installed build. */
var updateChannels = ["auto", "stable", "beta", "nightly"];
var updateModes = ["disabled", "download", "install"];
var updateFrequencies = ["daily", "weekly", "monthly"];
var logLevels = ["disabled", "basic", "detailed"];
var sections = ["start", "center", "end"];
var mediaScrollModes = ["always", "hover"];
/** Settings of older versions, dropped when their section is saved. */
var retired = ["wallpapers"];

function merge(defaults, overrides) {
    if (Array.isArray(defaults)) {
        if (!Array.isArray(overrides) || !overrides.every(value => typeof value === "string"))
            throw new Error("Expected a list of strings");
        return overrides.slice();
    }
    if (typeof defaults !== "object") {
        if (typeof overrides !== typeof defaults)
            throw new Error("Wrong setting type");
        return overrides;
    }
    if (!isObject(overrides))
        throw new Error("Expected a settings object");
    const result = Object.assign({}, defaults);
    for (const key of Object.keys(overrides)) {
        // A typo or a newer version's setting must not reset the others. It stays in the file.
        if (!Object.prototype.hasOwnProperty.call(defaults, key))
            continue;
        if (key === "shortcuts") {
            const shortcuts = overrides[key];
            if (!Array.isArray(shortcuts) || !shortcuts.every(validShortcut))
                throw new Error("Invalid shortcuts");
            result[key] = shortcuts;
        } else if (key === "rules") {
            const rules = overrides[key];
            if (!Array.isArray(rules) || !rules.every(validRule))
                throw new Error("Invalid tiling rules");
            result[key] = rules;
        } else if (key === "bindings") {
            if (!validBindings(overrides[key]))
                throw new Error("Invalid shortcuts");
            result[key] = overrides[key];
        } else if (key === "shellActions") {
            if (!validShellActions(overrides[key]))
                throw new Error("Invalid apps and commands");
            result[key] = overrides[key];
        } else if (key === "customThemes") {
            if (!validCustomThemes(overrides[key]))
                throw new Error("Invalid custom themes");
            result[key] = overrides[key];
        } else {
            result[key] = merge(defaults[key], overrides[key]);
        }
    }
    return result;
}

function isObject(value) {
    return value !== null && typeof value === "object" && !Array.isArray(value);
}

var matchers = ["process", "class", "title"];
var ruleActions = ["float", "ignore", "workspace"];

function validRule(rule) {
    if (!isObject(rule) || !ruleActions.includes(rule.action))
        return false;
    if (!Object.keys(rule).every(key => matchers.includes(key) || key === "action" || key === "workspace"))
        return false;
    if (!matchers.every(key => rule[key] === undefined || typeof rule[key] === "string") || !matchers.some(key => rule[key]?.trim().length))
        return false;
    if (rule.action === "workspace")
        return Number.isInteger(rule.workspace) && rule.workspace >= 1 && rule.workspace <= 9;
    return rule.workspace === undefined;
}

/** The agent's regex engine rejects lookaround and backreferences that JavaScript accepts. */
function titlePatternError(pattern) {
    try {
        new RegExp(pattern);
    } catch (e) {
        return "The title pattern isn't a valid regular expression.";
    }
    if (/\(\?<?[=!]|\\[1-9]|\\k</.test(pattern))
        return "Title patterns can't use lookaround or backreferences.";
    return "";
}

function validId(id) {
    return /^[a-z0-9-]{1,64}$/.test(id);
}

/** Let the agent validate shortcuts so one bad binding doesn't reset all settings. */
function validBindings(bindings) {
    return isObject(bindings) && Object.keys(bindings).every(id => validId(id) && (bindings[id] === null || typeof bindings[id] === "string"));
}

var shellActionTypes = ["app", "command"];

/** Apps and commands shortcuts run, by id. An app's target is its id in the app list. */
function validShellActions(actions) {
    return isObject(actions) && Object.keys(actions).every(id => {
        const action = actions[id];
        return validId(id) && isObject(action) && Object.keys(action).every(key => ["name", "type", "target"].includes(key)) && typeof action.name === "string" && action.name.trim().length > 0 && shellActionTypes.includes(action.type) && typeof action.target === "string" && action.target.trim().length > 0;
    });
}

/** New id for an app or command, from its name. The prefix reserves built-in ids even when the agent is offline. */
function shellActionId(name, taken) {
    const base = "custom-" + (String(name).toLowerCase().replace(/[^a-z0-9]+/g, "-").replace(/^-+|-+$/g, "").slice(0, 49) || "action");
    let id = base;
    for (let n = 2; taken.includes(id); ++n)
        id = base + "-" + n;
    return id;
}

var layouts = Layouts.layouts.map(layout => layout.id);
/** Keep the saved layout name but use Main and Stack until the user picks another. */
var retiredLayouts = ["mainStackTop", "centerMain", "rows", "grid"];

function retiredLayout(tiling) {
    return retiredLayouts.includes(tiling?.layout) ? tiling.layout : "";
}

/** Rules with one added (index -1), replaced, or removed (rule null). */
function withRule(rules, index, rule) {
    const next = rules.slice();
    if (rule === null)
        next.splice(index, 1);
    else if (index < 0)
        next.push(rule);
    else
        next[index] = rule;
    return next;
}

function matchesSearch(query, texts) {
    const words = String(query).toLowerCase().split(/\s+/).filter(Boolean);
    const haystack = texts.filter(Boolean).join(" ").toLowerCase();
    return words.every(word => haystack.includes(word));
}

function validCustomThemes(customThemes) {
    if (!isObject(customThemes))
        return false;
    return Object.keys(customThemes).every(name => {
        const theme = customThemes[name];
        return name.trim().length && !Object.prototype.hasOwnProperty.call(Themes.themes, name) && isObject(theme) && Object.keys(theme).every(key => ["base", "colors"].includes(key)) && Object.prototype.hasOwnProperty.call(Themes.themes, theme.base) && isObject(theme.colors) && Object.keys(theme.colors).every(role => Themes.roles.includes(role) && /^#[0-9a-fA-F]{6}$/.test(theme.colors[role]));
    });
}

function resolve(defaults, overrides) {
    const settings = merge(defaults, overrides);
    if (!["win", "alt", "ctrl + alt"].includes(settings.keys.modifier))
        throw new Error("Invalid key modifier");
    if (!mediaScrollModes.includes(settings.bar.mediaScroll))
        throw new Error("Invalid media scrolling");
    settings.bar = withoutRepeats(settings.bar);
    const cards = settings.dashboard.cards;
    if (cards.some((id, i) => !defaults.dashboard.cards.includes(id) || cards.indexOf(id) !== i))
        throw new Error("Invalid dashboard cards");
    settings.dashboard = Object.assign({}, settings.dashboard, {
        cards: cards.concat(defaults.dashboard.cards.filter(id => !cards.includes(id)))
    });
    if (!Object.values(settings.timer).every(value => Number.isSafeInteger(value) && value > 0 && value <= 1440))
        throw new Error("Invalid timer settings");
    const updates = settings.updates;
    if (!updateChannels.includes(updates.channel) || !updateModes.includes(updates.mode) || !updateFrequencies.includes(updates.frequency))
        throw new Error("Invalid update settings");
    if (!logLevels.includes(settings.logs.level))
        throw new Error("Invalid logging level");
    const weather = settings.weather;
    if (!["Auto", "Metric", "Imperial"].includes(weather.units) || !(Math.abs(weather.latitude) <= 90 && Math.abs(weather.longitude) <= 180))
        throw new Error("Invalid weather settings");
    const t = settings.tiling;
    if (!layouts.concat(retiredLayouts).includes(t.layout) || !Number.isInteger(t.gap) || t.gap < 0 || t.gap > 200 || !(t.ratio > 0 && t.ratio < 1))
        throw new Error("Invalid tiling settings");
    // The agent's RATIO_MIN and RATIO_MAX.
    settings.tiling = Object.assign({}, t, {
        ratio: Math.min(0.9, Math.max(0.1, t.ratio))
    });
    const look = settings.look;
    if (!Object.prototype.hasOwnProperty.call(Themes.themes, look.theme) && !Object.prototype.hasOwnProperty.call(look.customThemes, look.theme))
        throw new Error("Unknown theme " + look.theme);
    if (!dateFormats.includes(look.dateFormat))
        throw new Error("Invalid date format");
    if (!timeFormats.includes(look.timeFormat))
        throw new Error("Invalid time format");
    if (!look.font.trim())
        throw new Error("Empty font name");
    if (!Number.isInteger(look.fontSize) || look.fontSize < 10 || look.fontSize > 18)
        throw new Error("Invalid font size");
    return settings;
}

/** Bar settings with only the first copy of each widget. */
function withoutRepeats(bar) {
    const seen = new Set();
    const result = Object.assign({}, bar);
    for (const section of sections)
        result[section] = bar[section].filter(id => !seen.has(id) && seen.add(id));
    return result;
}

/** Settings page that changes a setting, such as "look.theme". */
function pageFor(setting) {
    if (["look.wallpaperSync", "look.syncedTheme", "look.lockScreenSync"].includes(setting))
        return "wallpaper";
    return setting === "shellActions" ? "keys" : setting.split(".")[0];
}

function widgets(ids, disabled) {
    return ids.filter(id => !disabled.includes(id) && Object.prototype.hasOwnProperty.call(widgetNames, id));
}

function withSection(overrides, section, changes) {
    const result = Object.assign({}, overrides);
    result[section] = Object.assign({}, overrides[section], changes);
    for (const key of retired)
        delete result[section][key];
    return result;
}

/** Older settings kept disabled widgets in their sections. Group them under "hidden". */
function widgetGroups(bar) {
    const groups = {};
    for (const section of sections)
        groups[section] = widgets(bar[section], bar.disabled);
    groups.hidden = Object.keys(widgetNames).filter(id => !sections.some(section => groups[section].includes(id)));
    return groups;
}

/** Group is a section or "hidden". */
function moveWidget(bar, id, group, beforeId) {
    const changes = {
        disabled: bar.disabled.filter(other => other !== id)
    };
    for (const section of sections)
        changes[section] = section === group ? moveBefore(bar[section], id, beforeId) : bar[section].filter(other => other !== id);
    return changes;
}

/** Screen names toggle. No names means all screens. */
function toggleScreen(screens, choice) {
    if (choice === "all" || choice === "primary")
        return [choice];
    const names = screens.filter(name => name !== "all" && name !== "primary");
    const next = names.includes(choice) ? names.filter(name => name !== choice) : names.concat([choice]);
    return next.length ? next : ["all"];
}
