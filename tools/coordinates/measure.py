"""Measure the timed and counted coordinate-spike binaries on consumer fixtures.

Run shuffled trials and emit CSV rows on standard output for results.csv.
"""

import csv
import random
import subprocess
import sys
from collections.abc import Iterator
from pathlib import Path

CASES = (
    "short",
    "nested",
    "recipe",
    "composed",
    "unicode",
    "large",
    "syntax",
    "invalid",
)
LAYOUTS = ("dense", "sparse", "ascii", "vector")
BACKENDS = ("std", "compat", "rogue")


def _experiments(case: str) -> Iterator[tuple[str, str, str]]:
    """Change one variable at a time around the scalar sparse reference."""
    for backend in BACKENDS:
        yield "validate", backend, "sparse"
        yield "total", backend, "sparse"
    if case == "invalid":
        return
    yield "parse", "std", "sparse"
    for layout in LAYOUTS:
        yield "build", "std", layout
        yield "lookup", "std", layout
        if layout != "sparse":
            yield "total", "std", layout


def _run(binary: Path, args: tuple[str, ...]) -> list[str]:
    """Run only the built-in benchmark, passing fixture names as data."""
    result = subprocess.run(
        [binary, *args], check=True, capture_output=True, text=True, timeout=60
    )
    fields = result.stdout.strip().split(",")
    _, phase, backend, layout = args
    selected = "Standard" if backend == "std" else backend.capitalize()
    expected = 8 if phase == "lookup" else 7
    if len(fields) != expected:
        raise ValueError(f"unexpected benchmark dispatch width for {args}")
    if (fields[0], fields[1], fields[3]) != (selected, layout.capitalize(), phase):
        raise ValueError(f"unexpected benchmark dispatch for {args}")
    return [fields[2], *fields[4:]]


def _collect(directory: Path) -> None:
    """Pair a timed process with an independently instrumented process."""
    writer = csv.writer(sys.stdout, lineterminator="\n")
    writer.writerow(
        [
            "run",
            "case",
            "phase",
            "backend",
            "layout",
            "bytes",
            "retained",
            "first_ns",
            "warm_ns",
            "ops_s",
            "peak_KiB",
            "allocations",
            "reallocations",
            "allocated_bytes",
        ]
    )
    order = [(case, *experiment) for case in CASES for experiment in _experiments(case)]
    generator = random.Random(23)
    for repeat in range(1, 8):
        generator.shuffle(order)
        for args in order:
            phase = args[1]
            timed = _run(directory / "timed", args)
            counted = _run(directory / "counted", args)
            if timed[:-3] != counted[:-3]:
                raise ValueError(f"instrumentation changed fixture size for {args}")
            first, warm, peak = timed[-3:]
            retained = timed[1] if phase == "lookup" else ""
            rate = round(1e9 / float(warm), 2)
            writer.writerow(
                [
                    repeat,
                    *args,
                    timed[0],
                    retained,
                    first,
                    warm,
                    rate,
                    peak,
                    *counted[-3:],
                ]
            )


if __name__ == "__main__":
    _collect(Path("target/release"))
