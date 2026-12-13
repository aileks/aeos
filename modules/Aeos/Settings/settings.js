.pragma library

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
    if (!overrides || typeof overrides !== "object" || Array.isArray(overrides))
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
        } else {
            result[key] = merge(defaults[key], overrides[key]);
        }
    }
    return result;
}

function validRule(rule) {
    return rule && ["float", "ignore"].includes(rule.action) && ["process", "class", "title"].some(key => typeof rule[key] === "string" && rule[key].length);
}

function resolve(defaults, overrides) {
    const settings = merge(defaults, overrides);
    if (!["win", "alt", "ctrl + alt"].includes(settings.keys.modifier))
        throw new Error("Invalid key modifier");
    const t = settings.tiling;
    if (!["mainStack", "mainStackTop", "columns", "rows", "bsp", "grid", "centerMain"].includes(t.layout) || !Number.isInteger(t.gap) || t.gap < 0 || !(t.ratio > 0 && t.ratio < 1))
        throw new Error("Invalid tiling settings");
    return settings;
}

function widgets(ids, disabled, registry) {
    return ids.filter(id => !disabled.includes(id) && Object.prototype.hasOwnProperty.call(registry, id));
}
