.pragma library

// waku's tiling layout IDs (src/features/tiling/layouts.cpp) and the names the bar shows.
const names = {
    mainstack: "Default",
    mainstacktop: "Main Above Stack",
    columns: "Columns",
    rows: "Rows",
    bsp: "BSP",
    grid: "Grid",
    centermain: "Centered Main"
};

// waku accepts IDs in any case and with "-", "_" or spaces; unknown IDs show as they are.
function layoutName(id) {
    return names[String(id).replace(/[-_ ]/g, "").toLowerCase()] ?? id;
}
