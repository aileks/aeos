.pragma library

function locations(response) {
    return (response.results ?? []).filter(place => place.name && Number.isFinite(place.latitude) && Number.isFinite(place.longitude)).map(place => ({
                location: [place.name, place.admin1, place.country].filter(Boolean).join(", "),
                latitude: place.latitude,
                longitude: place.longitude
            }));
}
// Weather Icons from the bundled Iosevka Nerd Font.
function conditions(code, daylight) {
    if (code === 0)
        return {
            summary: "Clear",
            glyph: daylight === 0 ? "\ue32b" : "\ue30d"
        };
    if (code === 1)
        return {
            summary: "Mostly clear",
            glyph: daylight === 0 ? "\ue379" : "\ue30c"
        };
    if (code === 2)
        return {
            summary: "Partly cloudy",
            glyph: daylight === 0 ? "\ue37e" : "\ue302"
        };
    if (code === 3)
        return {
            summary: "Overcast",
            glyph: "\ue312"
        };
    if (code === 45 || code === 48)
        return {
            summary: "Fog",
            glyph: "\ue313"
        };
    if (code >= 51 && code <= 57)
        return {
            summary: "Drizzle",
            glyph: "\ue31b"
        };
    if (code >= 61 && code <= 67)
        return {
            summary: "Rain",
            glyph: "\ue318"
        };
    if (code >= 71 && code <= 77 || code === 85 || code === 86)
        return {
            summary: "Snow",
            glyph: "\ue31a"
        };
    if (code >= 80 && code <= 82)
        return {
            summary: "Showers",
            glyph: "\ue319"
        };
    if (code >= 95 && code <= 99)
        return {
            summary: "Thunderstorms",
            glyph: "\ue31d"
        };
    return {
        summary: "Unknown",
        glyph: "\ue374"
    };
}
function forecast(response) {
    const c = response.current, d = response.daily, h = response.hourly;
    const values = [c.temperature_2m, c.wind_speed_10m, c.relative_humidity_2m, c.weather_code, d.temperature_2m_max[0], d.temperature_2m_min[0]];
    if (!values.every(Number.isFinite) || typeof c.time !== "string" || !Number.isInteger(h.time?.length) || h.time.length !== h.temperature_2m?.length)
        throw new Error("Missing conditions");
    const hours = [];
    for (let i = 0; i < h.time.length && hours.length < 6; i++) {
        const time = h.time[i];
        if (typeof time === "string" && time > c.time && Number.isFinite(h.temperature_2m[i]))
            hours.push(Object.assign(conditions(h.weather_code?.[i], h.is_day?.[i]), {
                time: time.slice(11, 16),
                temperature: Math.round(h.temperature_2m[i])
            }));
    }
    if (!hours.length)
        throw new Error("Missing forecast");
    return Object.assign(conditions(c.weather_code, c.is_day), {
        temperature: Math.round(values[0]),
        wind: Math.round(values[1]),
        humidity: values[2],
        high: Math.round(values[4]),
        low: Math.round(values[5]),
        hours: hours
    });
}
