"""Check the experiment matrix and paired CSV output without running a compiler."""

import csv
import io
import unittest
from contextlib import redirect_stdout
from pathlib import Path
from unittest.mock import Mock, patch

import measure


class MeasurementTests(unittest.TestCase):
    """Guard phase selection, instrumentation parity and throughput units."""

    def test_matrix(self) -> None:
        """Require unique rows, complete phase sets and all valid total layouts."""
        for case in measure.CASES:
            rows = list(measure._experiments(case))
            self.assertEqual(len(rows), len(set(rows)))
            if case == "invalid":
                self.assertEqual({row[0] for row in rows}, {"validate", "total"})
            else:
                self.assertEqual(
                    {row[0] for row in rows},
                    {"validate", "total", "build", "lookup", "parse"},
                )
                totals = [
                    layout
                    for phase, backend, layout in rows
                    if phase == "total" and backend == "std"
                ]
                self.assertCountEqual(totals, measure.LAYOUTS)

    def test_pairing(self) -> None:
        """Report operations per second from warm timing and separate counts."""
        output = io.StringIO()
        with (
            patch.object(measure, "CASES", ("invalid",)),
            patch.object(measure, "_run") as run,
            redirect_stdout(output),
        ):
            run.side_effect = [
                ["40", "100", "50", "8"],
                ["40", "2", "1", "16"],
            ] * 42
            measure._collect(Path("fixtures"))
        rows = list(csv.DictReader(io.StringIO(output.getvalue())))
        self.assertEqual(len(rows), 7 * 6)
        self.assertEqual(rows[0]["allocated_bytes"], "16")
        self.assertEqual(float(rows[0]["ops_s"]), 20_000_000)
        self.assertEqual(run.call_count, len(rows) * 2)

    def test_mismatch(self) -> None:
        """A different instrumented fixture cannot supply counts for a timing."""
        with patch.object(measure, "_run") as run, redirect_stdout(io.StringIO()):
            run.side_effect = [row.split(",") for row in ("1,2,3,4", "2,2,3,4")]
            with self.assertRaisesRegex(ValueError, "fixture size"):
                measure._collect(Path("fixtures"))

    def test_retained(self) -> None:
        """A lookup reports storage separately from first-call allocations."""
        output = io.StringIO()
        with (
            patch.object(measure, "CASES", ("short",)),
            patch.object(
                measure,
                "_experiments",
                return_value=[("lookup", "std", "sparse"), ("build", "std", "sparse")],
            ),
            patch("subprocess.run") as run,
            redirect_stdout(output),
        ):

            def reply(command: list[Path | str], **_kwargs: object) -> Mock:
                _, _, phase, _, _ = command
                retained = "24," if phase == "lookup" else ""
                return Mock(stdout=f"Standard,Sparse,38,{phase},{retained}100,50,8")

            run.side_effect = reply
            measure._collect(Path("fixtures"))
        rows = list(csv.DictReader(io.StringIO(output.getvalue())))
        self.assertEqual({row["phase"] for row in rows}, {"lookup", "build"})
        for row in rows:
            self.assertEqual(row["retained"], "24" if row["phase"] == "lookup" else "")
            self.assertEqual(row["first_ns"], "100")

    def test_dispatch_mismatch(self) -> None:
        """Never attribute a different selection or row shape to this trial."""
        for row in (
            "Compat,Vector,38,total,1,2,3",
            "Rogue,Dense,38,total,1,2,3",
            "Rogue,Vector,38,parse,1,2,3",
            "Rogue,Vector,38,total,24,1,2,3",
        ):
            with (
                self.subTest(row=row),
                patch("subprocess.run", return_value=Mock(stdout=row)),
                self.assertRaisesRegex(ValueError, "dispatch"),
            ):
                measure._run(Path("timed"), ("short", "total", "rogue", "vector"))
