.pragma library
.import "../Theme/themes.js" as Themes

// Every bar widget id with its name in the settings window. The bar shows ids missing here as nothing.
var widgetNames = {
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
    tasks: "Tasks"
};

var sections = ["start", "center", "end"];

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
        if (!Object.prototype.hasOwnProperty.call(defaults, key))
            throw new Error("Unknown setting " + key);
        if (key === "rules") {
            const rules = overrides[key];
            if (!Array.isArray(rules) || !rules.every(validRule))
                throw new Error("Invalid tiling rules");
            result[key] = rules;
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

function validRule(rule) {
    return rule && ["float", "ignore"].includes(rule.action) && ["process", "class", "title"].some(key => typeof rule[key] === "string" && rule[key].length);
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
    const t = settings.tiling;
    if (!["mainStack", "mainStackTop", "columns", "rows", "bsp", "grid", "centerMain"].includes(t.layout) || !Number.isInteger(t.gap) || t.gap < 0 || !(t.ratio > 0 && t.ratio < 1))
        throw new Error("Invalid tiling settings");
    const look = settings.look;
    if (!Object.prototype.hasOwnProperty.call(Themes.themes, look.theme) && !Object.prototype.hasOwnProperty.call(look.customThemes, look.theme))
        throw new Error("Unknown theme " + look.theme);
    if (!look.font.trim())
        throw new Error("Empty font name");
    return settings;
}

function widgets(ids, disabled) {
    return ids.filter(id => !disabled.includes(id) && Object.prototype.hasOwnProperty.call(widgetNames, id));
}

// A copy of the overrides with changes laid over one section, for Preferences.save.
function withSection(overrides, section, changes) {
    const result = Object.assign({}, overrides);
    result[section] = Object.assign({}, overrides[section], changes);
    return result;
}

// The bar section holding a widget, or "" when it isn't on the bar.
function sectionOf(bar, id) {
    return sections.find(section => bar[section].includes(id)) ?? "";
}

// Bar changes that move a widget to the end of a section and turn it on.
function placeWidget(bar, id, section) {
    const changes = {
        disabled: bar.disabled.filter(other => other !== id)
    };
    for (const name of sections)
        changes[name] = bar[name].filter(other => other !== id).concat(name === section ? [id] : []);
    return changes;
}

// Bar changes that move a widget one place within its section, or null at either end.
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

// Bar changes that turn a widget on or off. A widget turned on that isn't on the bar goes to the end.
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

// The bar screens after a click on "all", "primary" or a screen name. Names toggle; no names means all.
function toggleScreen(screens, choice) {
    if (choice === "all" || choice === "primary")
        return [choice];
    const names = screens.filter(name => name !== "all" && name !== "primary");
    const next = names.includes(choice) ? names.filter(name => name !== choice) : names.concat([choice]);
    return next.length ? next : ["all"];
}
