"""Timeline checks for browser captures. Run alongside compose.py with its dependencies."""

import json
from pathlib import Path
from tempfile import TemporaryDirectory
import unittest
from unittest.mock import patch

import compose


class Captures(unittest.TestCase):
    def test_presentation_time_selects_the_original_file_even_after_late_delivery(self):
        for seats in (2, 3, 4):
            with self.subTest(seats=seats), TemporaryDirectory() as tmp:
                root = Path(tmp)
                raw = root / "film"
                for i in range(seats):
                    camera = raw / str(i)
                    camera.mkdir(parents=True)
                    times = [1, 1.5, 1.25, 3] if i == seats - 1 else [1, 1.75, 3]
                    (camera / "times.json").write_text(json.dumps(times))
                    for j in range(len(times)):
                        (camera / f"{j}.jpg").write_text(str(times[j]))
                (raw / "0/audio.json").write_text('[[0.5, "running", 0]]')
                (raw / "marks.json").write_text('[[1, "LOBBY"], [2, "PLAY"], [3, "END"]]')
                with patch.object(compose, "caption"):
                    _, frames, offset = compose.browser_edit(raw, root, seats)
                self.assertEqual((frames, offset), (120, 0.5))
                for frame, expected in ((14, "1"), (15, "1.25"), (29, "1.25"), (30, "1.5")):
                    self.assertEqual((root / f"{seats-1}-{frame}.jpg").read_text(), expected)
                self.assertEqual((root / "0-30.jpg").read_text(), "1")
                self.assertEqual((root / "caption-60.png").readlink().name, "bar-1.png")


if __name__ == "__main__":
    unittest.main()
