.pragma library

/** Each theme maps its official palette to all roles in Colors.qml. */

var defaultTheme = "dustveil";

var themes = {
    "dustveil": {
        name: "Dustveil",
        light: false,
        wallpaper: "dustveil/dunes.png",
        colors: {
            bar: "#171717",
            surface: "#232323",
            hover: "#292929",
            selection: "#313131",
            border: "#494949",
            text: "#e2e2e2",
            textMuted: "#818181",
            accent: "#d6c99a",
            textOnAccent: "#171717",
            error: "#c29593",
            warning: "#cda98b",
            success: "#97af9b"
        }
    },
    "catppuccin-mocha": {
        name: "Catppuccin Mocha",
        light: false,
        wallpaper: "catppuccin/catppuccin-mocha.png",
        colors: {
            bar: "#181825",
            surface: "#1e1e2e",
            hover: "#313244",
            selection: "#45475a",
            border: "#6c7086",
            text: "#cdd6f4",
            textMuted: "#a6adc8",
            accent: "#cba6f7",
            textOnAccent: "#11111b",
            error: "#f38ba8",
            warning: "#f9e2af",
            success: "#a6e3a1"
        }
    },
    "catppuccin-latte": {
        name: "Catppuccin Latte",
        light: true,
        wallpaper: "catppuccin/catppuccin-latte.png",
        colors: {
            bar: "#e6e9ef",
            surface: "#eff1f5",
            hover: "#ccd0da",
            selection: "#bcc0cc",
            border: "#9ca0b0",
            text: "#4c4f69",
            textMuted: "#6c6f85",
            accent: "#8839ef",
            textOnAccent: "#eff1f5",
            error: "#d20f39",
            warning: "#df8e1d",
            success: "#40a02b"
        }
    },
    "rose-pine": {
        name: "Rosé Pine",
        light: false,
        wallpaper: "rose-pine/rose-pine.png",
        colors: {
            bar: "#191724",
            surface: "#1f1d2e",
            hover: "#26233a",
            selection: "#403d52",
            border: "#524f67",
            text: "#e0def4",
            textMuted: "#908caa",
            accent: "#c4a7e7",
            textOnAccent: "#191724",
            error: "#eb6f92",
            warning: "#f6c177",
            success: "#9ccfd8"
        }
    },
    "rose-pine-dawn": {
        name: "Rosé Pine Dawn",
        light: true,
        wallpaper: "rose-pine/rose-pine-dawn.png",
        colors: {
            bar: "#faf4ed",
            surface: "#fffaf3",
            hover: "#f2e9e1",
            selection: "#dfdad9",
            border: "#cecacd",
            text: "#464261",
            textMuted: "#797593",
            accent: "#907aa9",
            textOnAccent: "#faf4ed",
            error: "#b4637a",
            warning: "#ea9d34",
            success: "#56949f"
        }
    },
    "tokyo-night": {
        name: "Tokyo Night",
        light: false,
        wallpaper: "tokyo-night/tokyo-night.png",
        colors: {
            bar: "#16161e",
            surface: "#16161e",
            hover: "#292e42",
            selection: "#283457",
            border: "#3b4261",
            text: "#c0caf5",
            textMuted: "#a9b1d6",
            accent: "#7aa2f7",
            textOnAccent: "#16161e",
            error: "#db4b4b",
            warning: "#e0af68",
            success: "#9ece6a"
        }
    },
    "tokyo-night-day": {
        name: "Tokyo Night Day",
        light: true,
        wallpaper: "tokyo-night/tokyo-night-day.png",
        colors: {
            bar: "#d0d5e3",
            surface: "#d0d5e3",
            hover: "#c4c8da",
            selection: "#b7c1e3",
            border: "#a8aecb",
            text: "#3760bf",
            textMuted: "#6172b0",
            accent: "#2e7de9",
            textOnAccent: "#e1e2e7",
            error: "#c64343",
            warning: "#8c6c3e",
            success: "#587539"
        }
    },
    "gruvbox-dark": {
        name: "Gruvbox Dark",
        light: false,
        wallpaper: "gruvbox/gruvbox-dark.png",
        colors: {
            bar: "#1d2021",
            surface: "#282828",
            hover: "#3c3836",
            selection: "#504945",
            border: "#665c54",
            text: "#ebdbb2",
            textMuted: "#a89984",
            accent: "#fabd2f",
            textOnAccent: "#282828",
            error: "#fb4934",
            warning: "#fe8019",
            success: "#b8bb26"
        }
    },
    "gruvbox-light": {
        name: "Gruvbox Light",
        light: true,
        wallpaper: "gruvbox/gruvbox-light.png",
        colors: {
            bar: "#f2e5bc",
            surface: "#fbf1c7",
            hover: "#ebdbb2",
            selection: "#d5c4a1",
            border: "#bdae93",
            text: "#3c3836",
            textMuted: "#7c6f64",
            accent: "#b57614",
            textOnAccent: "#fbf1c7",
            error: "#9d0006",
            warning: "#af3a03",
            success: "#79740e"
        }
    },
    "dracula": {
        name: "Dracula",
        light: false,
        wallpaper: "dracula/dracula.png",
        colors: {
            bar: "#21222c",
            surface: "#282a36",
            hover: "#343746",
            selection: "#44475a",
            border: "#424450",
            text: "#f8f8f2",
            textMuted: "#6272a4",
            accent: "#bd93f9",
            textOnAccent: "#282a36",
            error: "#ff5555",
            warning: "#ffb86c",
            success: "#50fa7b"
        }
    }
};

/** Color roles, in the order the settings window lists them. */
var roles = Object.keys(themes[defaultTheme].colors);

function customTheme(id, customThemes) {
    return customThemes && Object.prototype.hasOwnProperty.call(customThemes, id) ? customThemes[id] : null;
}

/** Whether a new custom theme can use this name. Windows PowerShell can't read names that differ only in case. */
function isFreeName(name, customThemes) {
    const taken = Object.keys(themes).concat(Object.keys(customThemes), "__proto__");
    return name !== "" && !taken.some(other => other.toLowerCase() === name.toLowerCase());
}

/** Built-in theme a theme id stands for: itself, or a custom theme's base. */
function builtIn(id, customThemes) {
    const key = customTheme(id, customThemes)?.base ?? id;
    return Object.prototype.hasOwnProperty.call(themes, key) ? themes[key] : themes[defaultTheme];
}

function palette(id, customThemes) {
    const colors = builtIn(id, customThemes).colors;
    const overrides = customTheme(id, customThemes)?.colors;
    if (overrides)
        return Object.assign({}, colors, overrides);
    return colors;
}
