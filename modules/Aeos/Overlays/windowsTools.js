.pragma library

/** Applying one of these changes disables the named Windows feature. */
var disabledFeatures = {
    "snap-flyout": "Snap Layouts flyout",
    "snap-bar": "Snap bar",
    "snap-assist": "Snap Assist",
    "animations": "Window animations",
    "shortcuts": "Explorer Win shortcuts",
    "mouse-acceleration": "Mouse acceleration",
    "sticky-keys-prompt": "Sticky Keys prompt",
    "filter-keys-prompt": "Filter Keys prompt",
    "aero-shake": "Aero Shake",
    "edge-arrange": "Snap at screen edges",
    "alt-tab-tabs": "Edge tabs in Alt+Tab",
    "click-to-do": "Click to Do",
    "paint-ai": "AI in Paint",
    "notepad-ai": "AI in Notepad",
    "edge-copilot": "Copilot in Edge",
    "start-recommendations": "Start recommendations",
    "settings-suggestions": "Settings suggestions",
    "setup-reminders": "Setup reminders",
    "windows-tips": "Windows tips",
    "lock-screen-tips": "Lock screen tips",
    "web-search": "Web results in Search",
    "widgets": "Widgets and news feed",
    "onedrive-startup": "OneDrive at sign-in",
    "edge-prompts": "Edge prompts and background activity",
    "tailored-experiences": "Tailored experiences",
    "advertising-id": "Advertising ID",
    "feedback-prompts": "Feedback prompts",
    "activity-history": "Activity history",
    "transparency": "Transparency effects",
    "skip-lock-screen": "Lock screen"
};

var features = {
    "focus-follows-mouse": "Focus follows mouse",
    "focus-raise": "Raise focused window",
    "focus-delay": "Focus delay in milliseconds",
    "super-drag": "Mod+drag to move or resize",
    "quick-settings-key": "Win+A quick settings",
    "notifications-key": "Win+N notifications",
    "notification-popups": "Aeos notification pop-ups",
    "power-user-key": "Win+X power-user menu",
    "switcher-key": "Alt+Tab window switcher",
    "overview-key": "Win+Tab workspace overview",
    "classic-menu": "Full right-click menu (requires relog)",
    "caps-escape": "Caps Lock",
    "copilot-key": "Copilot key opens launcher",
    "copilot-app": "Copilot app",
    "recall": "Recall (requires reboot)",
    "widgets-app": "Widgets app",
    "windows-mode": "Sync light and dark mode",
    "accent-color": "Sync accent color",
    "focus-border": "Themed focus border",
    "square-corners": "Square window corners",
    "themed-title-bars": "Themed title bars",
    "sign-in-background": "Lock screen picture at sign-in",
    "automatic-sign-in": "Automatic sign-in"
};

function label(change, diagnosticDataOff) {
    if (change === "diagnostic-data")
        return diagnosticDataOff ? "Diagnostic data" : "Required diagnostic data only";
    return disabledFeatures[change] ?? features[change] ?? change;
}

function featureEnabled(change, diagnosticDataOff) {
    const disables = change.change === "diagnostic-data" ? diagnosticDataOff : !!disabledFeatures[change.change];
    return change.applied !== disables;
}

function state(change, diagnosticDataOff) {
    if (change.unavailable)
        return change.unavailable;
    if (change.recorded && !change.applied)
        return "Changed";
    if (change.confirm)
        return change.applied ? "Removed" : "Installed";
    const status = featureEnabled(change, diagnosticDataOff) ? "Enabled" : "Disabled";
    return change.applied && !change.recorded ? status + " in Windows" : status;
}

/** Agent's limit for `aeosctl focus-delay`. */
var focusDelayMaxMs = 5000;

function action(change, diagnosticDataOff) {
    if ((change.recorded && !change.applied) || change.change === "focus-delay")
        return "Restore";
    if (change.confirm)
        return change.recorded ? "Restore" : "Remove";
    if (change.change === "automatic-sign-in" && !change.recorded)
        return "Set up";
    return featureEnabled(change, diagnosticDataOff) ? "Disable" : "Enable";
}

/** The aeosctl command a change's button runs, or "" for no button. Aeos only reverts what it recorded. */
function verb(change) {
    if (change.unavailable)
        return "";
    if (change.recorded)
        return "revert";
    return change.applied || change.change === "focus-delay" ? "" : "apply";
}

/** Whether the agent carried out "Revert all". Its reply lists failed changes, unlike aeosctl's own errors. */
function agentReverted(reply) {
    return Array.isArray(reply?.failed);
}

function revertFailure(reply, exitCode, normalExit) {
    if (!reply)
        return "Revert all returned no valid reply. Check the Aeos agent and try again.";
    if (normalExit && exitCode === 0 && reply?.ok === true)
        return "";
    const failed = agentReverted(reply) ? reply.failed : [];
    if (failed.length > 0) {
        const lines = typeof reply.windowError === "string" ? ["Window recovery failed: " + reply.windowError] : [];
        lines.push("Couldn't restore:");
        for (const failure of failed)
            lines.push(label(failure?.change, true) + ": " + failure?.error);
        return lines.join("\n");
    }
    if (typeof reply?.error === "string" && reply.error.trim())
        return reply.error;
    return "Revert all failed. Check the Aeos agent and try again.";
}

var settingsPages = [
    {
        label: "Startup apps",
        target: "ms-settings:startupapps"
    },
    {
        label: "Windows Update",
        target: "ms-settings:windowsupdate"
    },
    {
        label: "Power",
        target: "ms-settings:powersleep"
    },
    {
        label: "Default apps",
        target: "ms-settings:defaultapps"
    }
];

var appsWithoutAiPolicy = [
    {
        label: "Photos",
        target: "ms-photos:"
    },
    {
        label: "Snipping Tool",
        target: "ms-screensketch:"
    }
];

/** Where to get back a removed app when Windows no longer holds a copy to register. */
var storePages = {
    "copilot-app": "ms-windows-store://pdp/?ProductId=9NHT9RB2F4HD",
    "widgets-app": "ms-windows-store://pdp/?ProductId=9MSSGKG348SP"
};

/** Management consoles and Task Manager request elevation themselves. */
var adminTools = [
    {
        label: "Admin Terminal",
        elevated: "wt.exe"
    },
    {
        label: "Task Manager",
        target: "taskmgr.exe"
    },
    {
        label: "Device Manager",
        target: "devmgmt.msc"
    },
    {
        label: "Disk Management",
        target: "diskmgmt.msc"
    },
    {
        label: "Event Viewer",
        target: "eventvwr.msc"
    },
    {
        label: "Computer Management",
        target: "compmgmt.msc"
    },
    {
        label: "Network Connections",
        target: "ncpa.cpl"
    },
    {
        label: "System",
        target: "ms-settings:about"
    },
    {
        label: "Installed apps",
        target: "ms-settings:appsfeatures"
    },
    {
        label: "Run",
        // Shell folder for Windows' Run dialog.
        target: "shell:::{2559a1f3-21d7-11d4-bdaf-00c04f60b9f0}"
    }
];
