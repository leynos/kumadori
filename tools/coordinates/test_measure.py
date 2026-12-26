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
        """Reject duplicate totals and invalid phases on malformed input."""
        for case in measure.CASES:
            rows = list(measure._experiments(case))
            self.assertEqual(len(rows), len(set(rows)))
            if case == "invalid":
                self.assertEqual({row[0] for row in rows}, {"validate", "total"})
            else:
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
            patch("subprocess.run") as run,
            redirect_stdout(output),
        ):
            run.side_effect = [
                Mock(stdout="40,100,50,8"),
                Mock(stdout="40,2,1,16"),
            ] * 42
            measure._collect(Path("fixtures"))
        rows = list(csv.DictReader(io.StringIO(output.getvalue())))
        self.assertEqual(len(rows), 7 * 6)
        self.assertEqual(rows[0]["allocated_bytes"], "16")
        self.assertEqual(float(rows[0]["ops_s"]), 20_000_000)
        self.assertEqual(run.call_count, len(rows) * 2)

    def test_mismatch(self) -> None:
        """A different instrumented fixture cannot supply counts for a timing."""
        with patch("subprocess.run") as run, redirect_stdout(io.StringIO()):
            run.side_effect = [Mock(stdout=row) for row in ("1,2,3,4", "2,2,3,4")]
            with self.assertRaisesRegex(ValueError, "fixture size"):
                measure._collect(Path("fixtures"))
