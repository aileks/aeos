.pragma library

/** Agent's layout IDs (aeos-agent-core layout.rs) in cycling order, with the names Aeos shows. */
var layouts = [
    {
        id: "mainStack",
        name: "Main + Stack",
        shortName: "M+S"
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

/** Unknown IDs show as is. */
function layoutName(id) {
    return layouts.find(layout => layout.id === id)?.name ?? id;
}

/** Name for the bar, where space is tight. */
function layoutShortName(id) {
    const layout = layouts.find(layout => layout.id === id);
    return layout?.shortName ?? layout?.name ?? id;
}
