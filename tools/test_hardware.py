"""Offline checks for sanitized hardware observations."""
import json
from pathlib import Path
import unittest

import rea_battery
import rea_gpu
import rea_workload


class HardwareTests(unittest.TestCase):
    def test_capacity_and_privacy(self):
        record = {"evidence_id": "ev_" + "a"*64, "normalized_result": {"value": {
            "CFBundleIdentifier": rea_battery.BUNDLE, "CFBundleVersion": "1"}}}
        data = {"AppleRawMaxCapacity": 300, "DesignCapacity": 400}
        observed = rea_battery.summarize(record, [{"BatteryData": data, "Serial": "private"}],
                                         {"SPPowerDataType": []})
        self.assertEqual(observed["capacity_percent"], 75)
        self.assertNotIn("private", json.dumps(observed))
        for field, value in (("sppower_battery_cycle_count", "NaN"),
                             ("sppower_battery_health", "serial 1234"),
                             ("sppower_battery_health_maximum_capacity", "raw log")):
            with self.assertRaises(ValueError):
                rea_battery.summarize(record, [{}], {"SPPowerDataType": [
                    {"sppower_battery_health_info": {field: value}}]})
        data["DesignCapacity"] = 0
        self.assertIsNone(rea_battery.summarize(record, [{"BatteryData": data}],
                                              {"SPPowerDataType": []})["capacity_percent"])
        record["normalized_result"]["value"]["CFBundleIdentifier"] = "other"
        with self.assertRaises(ValueError):
            rea_battery.summarize(record, [{}], {"SPPowerDataType": []})

    def test_gpu(self):
        device = {"CFBundleIdentifier": rea_gpu.BUNDLE, "IOClass": "AGXAcceleratorTest"}
        plist = {"CFBundleIdentifier": rea_gpu.BUNDLE, "IOKitPersonalities": {"test": device}}
        _, values = rea_gpu.observation(plist, [device])
        self.assertIsNone(values["Device Utilization %"])
        with self.assertRaises(ValueError):
            rea_gpu.observation(plist, [device, device])
        with self.assertRaises(ValueError):
            rea_gpu.observation(plist, [dict(device, PerformanceStatistics={"Device Utilization %": 101})])

    def test_replay(self):
        folder = Path(__file__).resolve().parents[1] / "evidence/hardware"
        csv = (folder / "passes.csv").read_text()
        saved = json.loads((folder / "report.json").read_text())
        self.assertEqual(json.loads(json.dumps(rea_workload.summarize(csv)))["medians"], saved["medians"])
        for invalid in (csv.replace("13967bbad1879e1e", "0", 1), csv.splitlines()[0],
                        csv.replace(",0,0,13967", ",0,2,13967", 1)):
            with self.assertRaises(ValueError):
                rea_workload.summarize(invalid)

    def test_absent_counters(self):
        row = dict(seconds="1", cpu_seconds="1", thermal_start="0", thermal_end="0",
                   cycles="", instructions="", pcycles="", ptime_seconds="", energy_nj="")
        self.assertEqual(rea_workload.metrics(row), {"seconds": 1, "avg_busy_cores": 1})
        with self.assertRaises(ValueError):
            rea_workload.metrics(dict(row, cycles="2", pcycles="3"))


if __name__ == "__main__":
    unittest.main()
