#!/usr/bin/env python3
"""Exercise the packaged water-table gate without Steam or game files."""
import json
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest


CHECK = Path(__file__).with_name("check-tables.py")


class WaterTablesCheck(unittest.TestCase):
    def setUp(self):
        directory = tempfile.TemporaryDirectory()
        self.addCleanup(directory.cleanup)
        self.tables = Path(directory.name)
        (self.tables / "scenes").mkdir()
        (self.tables / "buildid").write_text("4ebc5a11f68e91db\n", encoding="utf-8")
        (self.tables / "tables-format").write_text("8\n", encoding="utf-8")
        self.write_json("netdata.json", {"gameVersion": "2.210"})
        for planet, count in (("Prime", 156), ("Skeo", 98), ("Toxicity", 142), ("Aqualis", 52), ("Selenea", 11), ("Magnetaris", 145)):
            scene = {"waterSurfaces": [
                {"ignoreForEnergyDetection": True, "box": {}} for _ in range(count)
            ]}
            if planet == "Magnetaris":
                scene["lightningZones"] = [{} for _ in range(12)]
                scene["linkedSpawns"] = [{"source": i + 1} for i in range(19)]
                self.magnetaris = scene
            self.write_json(f"scenes/{planet}.json", scene)
        self.humble = [
            self.surface((463.19995, 222.0, 1292.3), (463.19995, 222.26420, 1292.3), "7-Herbs", "8-Trees"),
            self.surface((1393.0, 274.42572, 567.0), (1393.0, 274.95410, 567.0), "6-Moss", "7-Herbs"),
        ] + [{"ignoreForEnergyDetection": True, "box": {}} for _ in range(74)]

    @staticmethod
    def surface(root, pose, start, end):
        prefix = "TerraformStage:TerraformStage"
        return dict(active=True, ignoreForEnergyDetection=True, root={"position": root},
                    box={"position": pose, "center": [0, -23.389906, 0], "size": [100, 46.77979, 100]},
                    positioning={"changePosition": True, "hideBefore": prefix + start,
                                 "startTerraformStage": prefix + start, "endTerraformStage": prefix + end})

    def write_json(self, path, value):
        (self.tables / path).write_text(json.dumps(value), encoding="utf-8")

    def check(self):
        self.write_json("scenes/Humble.json", {"waterSurfaces": self.humble})
        return subprocess.run([sys.executable, "-O", str(CHECK), str(self.tables)],
                              capture_output=True, text=True, check=False)

    def test_missing_or_duplicate_scene_links(self):
        for rows in [[], [{"source": 1}] * 19]:
            self.magnetaris["linkedSpawns"] = rows
            self.write_json("scenes/Magnetaris.json", self.magnetaris)
            result = self.check()
            self.assertNotEqual(result.returncode, 0)
            self.assertIn("Magnetaris: linkedSpawns", result.stderr)

    def test_missing_lightning_zone(self):
        self.magnetaris["lightningZones"].pop()
        self.write_json("scenes/Magnetaris.json", self.magnetaris)
        result = self.check()
        self.assertNotEqual(result.returncode, 0)
        self.assertIn("Magnetaris: lightningZones", result.stderr)

    def test_valid_surfaces(self):
        result = self.check()
        self.assertEqual(result.returncode, 0, result.stderr)

    def test_stale_surface_count(self):
        self.humble.pop()
        result = self.check()
        self.assertNotEqual(result.returncode, 0)
        self.assertIn("Humble: count", result.stderr)

    def test_wrong_crystalfields_stage(self):
        self.humble[1]["positioning"]["endTerraformStage"] = "TerraformStage:TerraformStage8-Trees"
        result = self.check()
        self.assertNotEqual(result.returncode, 0)
        self.assertIn("Humble: (1393.0", result.stderr)

    def test_stale_tables_format(self):
        (self.tables / "tables-format").write_text("7\n", encoding="utf-8")
        result = self.check()
        self.assertNotEqual(result.returncode, 0)
        self.assertIn("tables-format", result.stderr)


if __name__ == "__main__":
    unittest.main()
