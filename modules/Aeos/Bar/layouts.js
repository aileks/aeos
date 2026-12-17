.pragma library

// The agent's layout IDs (aeos-agent-core layout.rs), in cycling order, with the names Aeos shows.
var layouts = [
    {
        id: "mainStack",
        name: "Default"
    },
    {
        id: "bsp",
        name: "BSP"
    },
    {
        id: "monocle",
        name: "Monocle"
    },
    {
        id: "columns",
        name: "Columns"
    },
    {
        id: "float",
        name: "Float"
    }
];

// Unknown IDs show as they are.
function layoutName(id) {
    return layouts.find(layout => layout.id === id)?.name ?? id;
}
