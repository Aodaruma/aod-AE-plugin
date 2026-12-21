"""Check AE's rendered alpha, source registration, and animated zero crossings."""
from pathlib import Path
from PIL import Image

ROOT = Path(__file__).resolve().parents[3] / "target" / "image-clip-smoke"
report = (ROOT / "report.txt").read_text(encoding="utf-8-sig")
assert "PASS" in report and "FAIL" not in report, report


def image(name):
    return Image.open(ROOT / f"{name}.png").convert("RGBA")


def alpha(name):
    return image(name).getchannel("A")


def bounds(name, expected):
    actual = alpha(name).getbbox()
    assert actual == expected, (name, actual, expected)


for depth in (8, 16, 32):
    suffix = f"-{depth}"
    for case, box in {
        "identity": (0, 0, 80, 40),
        "mixed": (28, 10, 52, 30),
        "edges": (12, 10, 76, 36),
        "centered": (20, 0, 60, 40),
        "zero": None,
        "half": (0, 0, 40, 40),
        "top": (0, 0, 80, 12),
    }.items():
        bounds(case + suffix, box)
    baseline = image("baseline" + suffix)
    assert image("identity" + suffix).tobytes() == baseline.tobytes(), depth
    centered = image("centered" + suffix)
    assert centered.crop((20, 0, 60, 40)).tobytes() == baseline.crop((40, 0, 80, 40)).tobytes()
    outside = alpha("outside" + suffix)
    assert [outside.getpixel((x, 20)) for x in (19, 20, 59, 60)] == [255, 0, 0, 255]
    soft = alpha("feather" + suffix)
    assert 0 < soft.getpixel((19, 20)) < soft.getpixel((20, 20)) < 255
    angled = alpha("angled" + suffix)
    assert angled.getpixel((20, 20)) == 0 and angled.getpixel((60, 20)) == 255
    assert len(angled.getcolors(256)) > 2
    assert len(alpha("hard" + suffix).getcolors(256)) == 2

bounds("key-zero", None)
bounds("key-half", (0, 10, 40, 30))
bounds("disabled", (0, 10, 80, 30))
bounds("separate-zero", (0, 10, 80, 30))
assert image("restored").tobytes() == image("key-half").tobytes()
assert image("reduced").size == (40, 20)
bounds("reduced", (14, 5, 26, 15))
print("PASS: 8/16/32 bpc, axis controls, recenter, animated zero, AA and reduced resolution")
