.pragma library

// Windows Settings pages Aeos links to instead of duplicating them.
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

// Apps without an AI policy, opened so the user can turn AI off in their own settings.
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

// Where to get back an app Aeos removed when Windows no longer holds a copy to register.
var storePages = {
    "copilot-app": "ms-windows-store://pdp/?ProductId=9NHT9RB2F4HD",
    "widgets-app": "ms-windows-store://pdp/?ProductId=9MSSGKG348SP"
};

// Windows' admin tools in the power-user menu. Management consoles and Task Manager raise
// their own elevation prompt; Terminal is started elevated on purpose.
var adminTools = [
    {
        label: "Terminal (admin)",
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
        // The shell folder for Windows' Run dialog.
        target: "shell:::{2559a1f3-21d7-11d4-bdaf-00c04f60b9f0}"
    }
];
