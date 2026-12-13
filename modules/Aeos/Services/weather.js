.pragma library

function locations(response) {
    return (response.results ?? []).filter(place => place.name && Number.isFinite(place.latitude) && Number.isFinite(place.longitude)).map(place => ({
                location: [place.name, place.admin1, place.country].filter(Boolean).join(", "),
                latitude: place.latitude,
                longitude: place.longitude
            }));
}
function conditions(code) {
    if (code === 0)
        return "Clear";
    if (code === 1)
        return "Mostly clear";
    if (code === 2)
        return "Partly cloudy";
    if (code === 3)
        return "Overcast";
    if (code === 45 || code === 48)
        return "Fog";
    if (code >= 51 && code <= 57)
        return "Drizzle";
    if (code >= 61 && code <= 67)
        return "Rain";
    if (code >= 71 && code <= 77 || code === 85 || code === 86)
        return "Snow";
    if (code >= 80 && code <= 82)
        return "Showers";
    if (code >= 95 && code <= 99)
        return "Thunderstorms";
    return "Unknown";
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
            hours.push({
                time: time.slice(11, 16),
                temperature: Math.round(h.temperature_2m[i])
            });
    }
    if (!hours.length)
        throw new Error("Missing forecast");
    return {
        temperature: Math.round(values[0]),
        wind: Math.round(values[1]),
        humidity: values[2],
        summary: conditions(values[3]),
        high: Math.round(values[4]),
        low: Math.round(values[5]),
        hours: hours
    };
}
