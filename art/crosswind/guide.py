"""Project the gameplay markers onto the 84 m wide Blender plan."""

from PIL import Image, ImageDraw, ImageEnhance
from bake import pins, root, table


def draw_map():
    dest = root / "target/crosswind"
    sky = Image.open(dest / "plan.png").convert("RGB")
    assert sky.size == (1458, 972), "fix: render plates.py at the original framing"
    sky = ImageEnhance.Contrast(sky).enhance(1.24)
    sky = Image.blend(sky, Image.new("RGB", sky.size, "#092844"), 0.32)
    width = sky.width
    scale = width / 84
    paint = ImageDraw.Draw(sky, "RGBA")

    def pt(x, y):
        return round(width / 2 + y * scale), round(sky.height / 2 + x * scale)

    ink = "#081828"
    gold = "#ffcf37"
    teal = "#76f1f1"
    for y, color in [(-39, gold), (39, teal)]:
        paint.line([pt(-26, y), pt(26, y)], color, width=12)
    # Two short gaps between each side lane and the bridge.
    for x in [-18, 0, 18]:
        for y in range(-25, 25, 2):
            path = [pt(x, y), pt(x, y + 1)]
            paint.line(path, (5, 21, 39, 164), width=10)
            paint.line(path, "#fff6d4", width=5)
    for x, y, z in pins():
        u, v = pt(x, y)
        paint.ellipse((u - 11, v - 11, u + 11, v + 11), ink)
        paint.ellipse((u - 7, v - 7, u + 7, v + 7), outline=gold, width=5)
    for key, color in [("LAUNCH", teal), ("STRIPS", gold)]:
        for x, y in table(key):
            u, v = pt(x, y)
            paint.rounded_rectangle(
                (u - 28, v - 28, u + 28, v + 28), 8, color, ink, width=5
            )
            for r in [-8, 8]:
                chevron = [(-6 + r, -14), (4 + r, 0), (-6 + r, 14)]
                path = [
                    (u + b, v - a)
                    if key == "LAUNCH"
                    else (u + a * (-1 if y > 0 else 1), v + b)
                    for a, b in chevron
                ]
                paint.line(path, ink, width=7, joint="curve")
    for x, y, z in table("HEARTS"):
        u, v = pt(x, y)
        paint.ellipse((u - 32, v - 32, u + 32, v + 32), ink)
        paint.ellipse(
            (u - 27, v - 27, u + 27, v + 27), "#148256", outline="#58ffa1", width=4
        )
        paint.rectangle((u - 6, v - 17, u + 6, v + 17), "white")
        paint.rectangle((u - 17, v - 6, u + 17, v + 6), "white")
    sky.save(dest / "routes.png")
    sky.resize((900, 600), Image.Resampling.LANCZOS).save(
        root / "web/routes.webp", quality=86, method=6
    )


if __name__ == "__main__":
    draw_map()
