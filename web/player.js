const query = new URLSearchParams(location.search);
var Module = {
    canvas: document.querySelector("canvas"),
    arguments: query.has("playtest") ? [
        "--playtest",
        ...(query.has("baseline") ? ["--baseline"] : []),
        ...(query.has("reward") ? ["--playtest-s"] : []),
        ...(query.has("spectate") ? ["--playtest-spectate"] : []),
        ...["bench", "burst", "finish"].flatMap(key => {
            const n = query.get(key);
            if (!(key === "finish" ? /^[0-3]$/ : /^[0-2]$/).test(n ?? "")) return [];
            return [`--${key === "bench" ? key : "playtest-" + key}=${n}`];
        }),
    ] : [],
    onRuntimeInitialized() { document.getElementById("status").hidden = true; },
    onAbort() {
        const status = document.getElementById("status");
        status.hidden = false;
        status.textContent = "无法启动，请重新打开游戏。";
    },
};
