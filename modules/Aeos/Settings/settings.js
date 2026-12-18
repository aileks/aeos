.pragma library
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

function shiftCard(cards, id, offset) {
    const from = cards.indexOf(id);
    const to = from + offset;
    if (from < 0 || to < 0 || to >= cards.length)
        return cards;
    const next = cards.slice();
    next.splice(from, 1);
    next.splice(to, 0, id);
    return next;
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
var sections = ["start", "center", "end"];
/**
 * Settings older versions wrote. Reading skips them. Writing their section drops them.
 * look.wallpapers held Phase 3's image per theme.
 */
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
        if (!Object.prototype.hasOwnProperty.call(defaults, key)) {
            if (retired.includes(key))
                continue;
            throw new Error("Unknown setting " + key);
        }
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

/** A rule matches on at least one of process, class, and title. A workspace rule names 1 to 9. */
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

/** Ids of actions, apps, and commands. */
function validId(id) {
    return /^[a-z0-9-]{1,64}$/.test(id);
}

/**
 * Shortcut overrides by action id. The agent checks the shortcuts itself and reports problems, so
 * one bad shortcut doesn't reset every other setting.
 */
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

/** New id for an app or command, from its name. */
function shellActionId(name, actions) {
    const base = String(name).toLowerCase().replace(/[^a-z0-9]+/g, "-").replace(/^-+|-+$/g, "").slice(0, 56) || "action";
    let id = base;
    for (let n = 2; Object.prototype.hasOwnProperty.call(actions, id); ++n)
        id = base + "-" + n;
    return id;
}

var layouts = ["mainStack", "bsp", "monocle", "columns", "float"];
/**
 * Layouts Aeos no longer has. A saved one is kept until the user picks another. Main and stack is
 * used meanwhile.
 */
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

/** Whether every search word appears in one of the texts, ignoring case. */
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
    const cards = settings.dashboard.cards;
    if (cards.some((id, i) => !defaults.dashboard.cards.includes(id) || cards.indexOf(id) !== i))
        throw new Error("Invalid dashboard cards");
    settings.dashboard = Object.assign({}, settings.dashboard, {
        cards: cards.concat(defaults.dashboard.cards.filter(id => !cards.includes(id)))
    });
    if (!Object.values(settings.timer).every(value => Number.isSafeInteger(value) && value > 0 && value <= 1440))
        throw new Error("Invalid timer settings");
    const weather = settings.weather;
    if (!["Auto", "Metric", "Imperial"].includes(weather.units) || !(Math.abs(weather.latitude) <= 90 && Math.abs(weather.longitude) <= 180))
        throw new Error("Invalid weather settings");
    const t = settings.tiling;
    if (!layouts.concat(retiredLayouts).includes(t.layout) || !Number.isInteger(t.gap) || t.gap < 0 || t.gap > 200 || !(t.ratio > 0 && t.ratio < 1))
        throw new Error("Invalid tiling settings");
    const look = settings.look;
    if (!Object.prototype.hasOwnProperty.call(Themes.themes, look.theme) && !Object.prototype.hasOwnProperty.call(look.customThemes, look.theme))
        throw new Error("Unknown theme " + look.theme);
    if (!dateFormats.includes(look.dateFormat))
        throw new Error("Invalid date format");
    if (!timeFormats.includes(look.timeFormat))
        throw new Error("Invalid time format");
    if (!look.font.trim())
        throw new Error("Empty font name");
    return settings;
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

function sectionOf(bar, id) {
    return sections.find(section => bar[section].includes(id)) ?? "";
}

function placeWidget(bar, id, section) {
    const changes = {
        disabled: bar.disabled.filter(other => other !== id)
    };
    for (const name of sections)
        changes[name] = bar[name].filter(other => other !== id).concat(name === section ? [id] : []);
    return changes;
}

/** Returns null at either end. */
function shiftWidget(bar, id, offset) {
    const section = sectionOf(bar, id);
    if (!section)
        return null;
    const list = bar[section].slice();
    const from = list.indexOf(id);
    const to = from + offset;
    if (to < 0 || to >= list.length)
        return null;
    list.splice(from, 1);
    list.splice(to, 0, id);
    const changes = {};
    changes[section] = list;
    return changes;
}

/** A widget turned on that isn't on the bar goes to the end of the end section. */
function setWidgetEnabled(bar, id, enabled) {
    if (!enabled)
        return {
            disabled: bar.disabled.includes(id) ? bar.disabled : bar.disabled.concat([id])
        };
    if (!sectionOf(bar, id))
        return placeWidget(bar, id, "end");
    return {
        disabled: bar.disabled.filter(other => other !== id)
    };
}

/** Screen names toggle. No names means all screens. */
function toggleScreen(screens, choice) {
    if (choice === "all" || choice === "primary")
        return [choice];
    const names = screens.filter(name => name !== "all" && name !== "primary");
    const next = names.includes(choice) ? names.filter(name => name !== choice) : names.concat([choice]);
    return next.length ? next : ["all"];
}
