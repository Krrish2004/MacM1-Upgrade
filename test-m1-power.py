"""Exercise the controller without invoking sudo or writing system preferences."""
import os
import runpy
import subprocess
import unittest
from pathlib import Path
from unittest.mock import patch

SCRIPT = Path(__file__).resolve().with_name("m1-power")
api = runpy.run_path(str(SCRIPT))
set_mode = api["set_mode"]
settings = "Battery Power:\n lowpowermode 0\nAC Power:\n lowpowermode 0"


class ControllerTests(unittest.TestCase):
    @patch("subprocess.run")
    @patch("subprocess.check_output")
    def test_preview_and_noop(self, read, run):
        read.side_effect = [settings, "lowpowermode", settings]
        set_mode("battery", "low", False)
        set_mode("ac", "normal", True)
        run.assert_not_called()

    @patch("subprocess.run")
    @patch("subprocess.check_output")
    def test_battery_only(self, read, run):
        read.side_effect = [settings, "lowpowermode", settings.replace("mode 0", "mode 1", 1)]
        set_mode("battery", "low", True)
        run.assert_called_once_with(["/usr/bin/sudo", "/usr/bin/pmset", "-b", "lowpowermode", "1"], check=True)

    @patch("subprocess.run")
    @patch("subprocess.check_output")
    def test_failed_verification(self, read, run):
        read.side_effect = [settings, "lowpowermode", settings]
        with self.assertRaises(ValueError):
            set_mode("ac", "low", True)

    @patch("subprocess.run")
    @patch("subprocess.check_output", return_value="Battery Power:")
    def test_missing_policy(self, read, run):
        with self.assertRaises(ValueError):
            set_mode("ac", "normal", True)
        run.assert_not_called()

    @unittest.skipUnless(os.uname().sysname == "Darwin" and
                         subprocess.check_output(["/usr/sbin/sysctl", "-n", "hw.model"]).strip() == b"MacBookAir10,1",
                         "M1 Air required")
    def test_child_scope(self):
        before = os.environ.get("RAYON_NUM_THREADS")
        value = subprocess.check_output([SCRIPT, "run", "4", "--", "/usr/bin/printenv", "RAYON_NUM_THREADS"])
        self.assertEqual(value.strip(), b"4")
        self.assertEqual(os.environ.get("RAYON_NUM_THREADS"), before)


if __name__ == "__main__":
    unittest.main()
