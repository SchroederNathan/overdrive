"""Timeline checks for browser captures. Run alongside compose.py with its dependencies."""

import json
from pathlib import Path
from tempfile import TemporaryDirectory
import unittest
from unittest.mock import patch

import compose


class Captures(unittest.TestCase):
    def test_short_edit_uses_all_four_cameras_without_repeating_a_tick(self):
        import highlights

        shots = list(highlights.timeline(compose.recording(4)[2]))
        self.assertEqual({seat for seat, *_ in shots}, set(range(4)))
        seen = [tick for _, _, start, length, _ in shots for tick in range(start, start + length)]
        self.assertEqual(len(seen), 24 * compose.FPS)
        self.assertEqual(seen, sorted(set(seen)))
        with self.assertRaisesRegex(SystemExit, "fix:"):
            list(highlights.timeline([(1, 2, "Too short")]))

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
