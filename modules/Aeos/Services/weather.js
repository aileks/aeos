.pragma library

function locations(response) {
    return (response.results ?? []).filter(place => place.name && Number.isFinite(place.latitude) && Number.isFinite(place.longitude)).map(place => ({
                location: [place.name, place.admin1, place.country].filter(Boolean).join(", "),
                latitude: place.latitude,
                longitude: place.longitude
            }));
}
/** Weather Icons from the bundled Iosevka Nerd Font. */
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
/** Eight compass directions, clockwise from north. */
var winds = [
    {
        letters: "N",
        name: "north"
    },
    {
        letters: "NE",
        name: "northeast"
    },
    {
        letters: "E",
        name: "east"
    },
    {
        letters: "SE",
        name: "southeast"
    },
    {
        letters: "S",
        name: "south"
    },
    {
        letters: "SW",
        name: "southwest"
    },
    {
        letters: "W",
        name: "west"
    },
    {
        letters: "NW",
        name: "northwest"
    }
];
function forecast(response) {
    const c = response.current, d = response.daily;
    if (![c.temperature_2m, c.wind_speed_10m, c.wind_direction_10m, c.relative_humidity_2m, c.weather_code, d.temperature_2m_max[0], d.temperature_2m_min[0]].every(Number.isFinite))
        throw new Error("Missing conditions");
    const days = [];
    // Today's high and low already show with the current conditions.
    for (let i = 1; i <= 5; i++) {
        const high = d.temperature_2m_max[i], low = d.temperature_2m_min[i], code = d.weather_code[i];
        if (!/^\d{4}-\d{2}-\d{2}$/.test(d.time[i]) || ![high, low, code].every(Number.isFinite))
            throw new Error("Missing daily forecast");
        days.push(Object.assign(conditions(code, 1), {
            date: d.time[i],
            high: Math.round(high),
            low: Math.round(low)
        }));
    }
    const wind = Math.round(c.wind_speed_10m);
    // Open-Meteo gives the direction the wind comes from, in degrees.
    const blowing = winds[Math.round((c.wind_direction_10m + 180) / 45) % 8];
    return Object.assign(conditions(c.weather_code, c.is_day), {
        temperature: Math.round(c.temperature_2m),
        wind: wind,
        windDirection: wind ? blowing.letters : "",
        windToward: wind ? blowing.name : "",
        humidity: c.relative_humidity_2m,
        high: Math.round(d.temperature_2m_max[0]),
        low: Math.round(d.temperature_2m_min[0]),
        days: days
    });
}
