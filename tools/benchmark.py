"""Windows 11 desktop counters. Run with 64-bit Python 3, no extra packages.

python tools/benchmark.py benchmarks/<run>/idle.csv --settle 300 --seconds 900
python tools/benchmark.py benchmarks/<run>/active.csv --seconds 900 --interval 1

To end an active recording early, create active.stop next to active.csv.
"""

import argparse
import csv
import ctypes as ct
import os
import re
import sys
import time
from collections import defaultdict
from datetime import datetime, timezone
from pathlib import Path

pdh = ct.WinDLL("pdh")
DWORD = ct.c_uint32
DOUBLE = 0x200
NOCAP100 = 0x8000
MORE_DATA = 0x800007D2
INVALID_DATA = 0xC0000BBA
MIB = 1024 * 1024
CORES = os.cpu_count()

# Values from Process V2 refer to a process name and PID, so opening another
# Explorer or ChatGPT process cannot silently renumber existing instances.
PROCESS = {
    "cpu_pct": "% Processor Time",
    "resident_private_mib": "Working Set - Private",
    "private_commit_mib": "Private Bytes",
    "working_mib": "Working Set",
    "threads": "Thread Count",
    "handles": "Handle Count",
}
SYSTEM = {
    "cpu_pct": r"\Processor(_Total)\% Processor Time",
    "available_mib": r"\Memory\Available Bytes",
    "committed_mib": r"\Memory\Committed Bytes",
    "read_mib_s": r"\PhysicalDisk(_Total)\Disk Read Bytes/sec",
    "write_mib_s": r"\PhysicalDisk(_Total)\Disk Write Bytes/sec",
    "processes": r"\System\Processes",
    "threads": r"\System\Threads",
}
GPU = r"\GPU Engine(*)\Utilization Percentage"
ENGINE = re.compile(r"pid_(\d+)_(.+?_eng_\d+)_engtype_", re.I)
NAMES = {
    "waku": "waku", "aeos-agent": "agent", "aeosctl": "aeosctl",
    "aeos-shell": "supervisor", "aeos-files": "files", "aeos-update": "updater",
    "explorer": "explorer", "dwm": "dwm", "chatgpt": "chatgpt",
    "shellexperiencehost": "windows_ui", "startmenuexperiencehost": "windows_ui",
    "searchhost": "windows_ui", "shellhost": "windows_ui",
}
AEOS = {"waku", "agent", "aeosctl", "supervisor", "files", "updater"}


class Value(ct.Structure):
    _fields_ = [("status", DWORD), ("number", ct.c_double)]


class Item(ct.Structure):
    _fields_ = [("name", ct.c_wchar_p), ("value", Value)]


class LastInput(ct.Structure):
    _fields_ = [("size", DWORD), ("tick", DWORD)]


def idle_seconds():
    last = LastInput(ct.sizeof(LastInput), 0)
    if ct.windll.user32.GetLastInputInfo(ct.byref(last)):
        return ((ct.windll.kernel32.GetTickCount() - last.tick) & 0xFFFFFFFF) / 1000
    return None


def check(status, operation):
    if status:
        raise OSError(f"{operation}: PDH status {status & 0xFFFFFFFF:#x}")


class MissingSample(Exception):
    pass


def values(counters, key):
    # The instance list can change between sizing and reading the array.
    for _ in range(3):
        size, count = DWORD(), DWORD()
        args = (counters[key], DOUBLE | NOCAP100, ct.byref(size), ct.byref(count))
        status = pdh.PdhGetFormattedCounterArrayW(*args, None) & 0xFFFFFFFF
        if status == MORE_DATA:
            buffer = ct.create_string_buffer(size.value)
            status = pdh.PdhGetFormattedCounterArrayW(*args, buffer) & 0xFFFFFFFF
            if status == 0:
                break
        if status not in (MORE_DATA, INVALID_DATA):
            check(status, key)
    else:
        raise MissingSample(f"{key}: PDH status {status:#x}")
    items = ct.cast(buffer, ct.POINTER(Item))
    valid = False
    for index in range(count.value):
        item = items[index]
        if item.value.status in (0, 1):
            valid = True
            yield item.name, item.value.number
    if not valid:
        raise MissingSample(f"{key}: no valid readings")


def sample(counters):
    system = {}
    for key in SYSTEM:
        value = next(values(counters, key))[1]
        system[key] = value / MIB if "_mib" in key else value
    groups = defaultdict(lambda: defaultdict(float))
    by_pid = {}
    for key in PROCESS:
        for name, value in values(counters, "proc_" + key):
            app, _, pid = name.lower().rpartition(":")
            if not pid.isdecimal() or pid == "0":
                continue
            if pid not in by_pid:
                group = NAMES.get(app, "other")
                if app.startswith("codex"):
                    group = "codex"
                if int(pid) == os.getpid():
                    group = "sampler"
                by_pid[pid] = group
                groups[group]["processes"] += 1
            if key == "cpu_pct":
                value /= CORES
            elif key.endswith("_mib"):
                value /= MIB
            groups[by_pid[pid]][key] += value

    # Sum across processes sharing an engine. Distinct engines can run in
    # parallel, so use the busiest engine rather than adding their percentages.
    engines = defaultdict(lambda: defaultdict(float))
    for name, value in values(counters, "gpu"):
        match = ENGINE.match(name)
        if not match:
            continue
        pid, engine = match.groups()
        group = by_pid.get(pid, "other")
        engines["system"][engine] += value
        engines[group][engine] += value
        if group in AEOS:
            engines["aeos"][engine] += value
    for group in AEOS.intersection(groups):
        for key, value in groups[group].items():
            groups["aeos"][key] += value
    system["handles"] = sum(g["handles"] for name, g in groups.items() if name != "aeos")
    groups["system"] = system
    for name, totals in groups.items():
        if engines["system"]:
            totals["gpu_pct"] = max(engines[name].values(), default=0)
    return groups


def run(args, query):
    paths = {**SYSTEM, "gpu": GPU}
    for key, field in PROCESS.items():
        paths["proc_" + key] = "\\Process V2(*)\\" + field
    counters = {}
    for key, path in paths.items():
        handle = ct.c_void_p()
        check(pdh.PdhAddEnglishCounterW(query, path, 0, ct.byref(handle)), path)
        counters[key] = handle
    fields = ["utc", "elapsed_s", "interval_s", "idle_s", "collection_ms", "group",
              *dict.fromkeys([*SYSTEM, *PROCESS, "gpu_pct"])]
    stop = args.output.with_suffix(".stop")
    with args.output.open("x", newline="", encoding="utf-8") as stream:
        writer = csv.DictWriter(stream, fieldnames=fields)
        writer.writeheader()
        check(pdh.PdhCollectQueryData(query), "prime")
        time.sleep(max(1, args.settle))
        check(pdh.PdhCollectQueryData(query), "start")
        start = previous = time.monotonic()
        print("Started", datetime.now(timezone.utc).isoformat(), flush=True)
        for offset in range(args.interval, args.seconds + 1, args.interval):
            time.sleep(max(0, start + offset - time.monotonic()))
            now = time.monotonic()
            utc = datetime.now(timezone.utc).isoformat(timespec="milliseconds")
            check(pdh.PdhCollectQueryData(query), "collect")
            interval = now - previous
            previous = now
            try:
                groups = sample(counters)
            except MissingSample as error:
                print(utc, "Skipped sample", error, file=sys.stderr, flush=True)
                if stop.exists():
                    break
                continue
            info = dict(utc=utc, elapsed_s=round(now - start, 4), interval_s=round(interval, 4),
                        idle_s=idle_seconds(), collection_ms=round((time.monotonic() - now) * 1000, 2))
            for group, metrics in groups.items():
                writer.writerow({**info, "group": group, **{k: round(v, 6) for k, v in metrics.items()}})
            if offset % 15 == 0 or offset == args.interval:
                stream.flush()
            if stop.exists():
                break
        print("Finished", utc, flush=True)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("output", type=Path)
    parser.add_argument("--seconds", type=int, required=True)
    parser.add_argument("--interval", type=int, default=5)
    parser.add_argument("--settle", type=int, default=1)
    args = parser.parse_args()
    if args.interval < 1 or args.seconds < args.interval or args.seconds % args.interval:
        parser.error("duration must be a positive multiple of the sampling interval")
    args.output.parent.mkdir(parents=True, exist_ok=True)
    query = ct.c_void_p()
    check(pdh.PdhOpenQueryW(None, 0, ct.byref(query)), "open query")
    try:
        # Keep the display workload comparable without changing the power plan.
        if not ct.windll.kernel32.SetThreadExecutionState(0x80000003):
            raise ct.WinError()
        run(args, query)
    finally:
        ct.windll.kernel32.SetThreadExecutionState(0x80000000)
        pdh.PdhCloseQuery(query)
