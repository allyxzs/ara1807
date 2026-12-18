#!/usr/bin/env python3
"""Generate assets/print.png and assets/demo.gif with PIL.

Mirrors the real dark UI (fuel gauge road, accent #facc15) with the fixed
demo values. Deterministic: no randomness, no network.
"""
import math
from pathlib import Path

from PIL import Image, ImageDraw, ImageFont

ROOT = Path(__file__).resolve().parent.parent
ASSETS = ROOT / "assets"
BG = (22, 17, 4)
PANEL = (42, 33, 8)
ACCENT = (250, 204, 21)
ACCENT2 = (251, 146, 60)
TEXT = (244, 246, 251)
MUTED = (167, 176, 194)
CARDS = [('Trip total', '$235.30'), ('Per passenger', '$78.43'), ('Fuel (L)', '33.6'), ('Refuel stops', '1')]
TITLE = "ARA 1807 \u00b7 Car Trip Fuel Calculator"
VARIANT = "fuel gauge road"


def font(size, bold=False):
    names = [
        "/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf" if bold
        else "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
        "/usr/share/fonts/truetype/liberation/LiberationSans-Bold.ttf" if bold
        else "/usr/share/fonts/truetype/liberation/LiberationSans-Regular.ttf",
    ]
    for name in names:
        try:
            return ImageFont.truetype(name, size)
        except OSError:
            continue
    return ImageFont.load_default()


def hero(d, x, y, w, phase):
    d.rounded_rectangle([x, y, x + w, y + 190], 22, fill=PANEL, outline=(255, 255, 255, 60))
    if VARIANT == "commute cost columns":
        heights = [0.95, 0.42, 0.47, 0.06, 0.02, 0.85]
        bw = w / 6
        for i, h in enumerate(heights):
            bh = 20 + h * 130 * min(1.0, phase * 1.6)
            d.rounded_rectangle([int(x + i * bw + 18), int(y + 170 - bh),
                                 int(x + (i + 1) * bw - 18), int(y + 170)],
                                8, fill=ACCENT if i % 2 == 0 else ACCENT2)
    elif VARIANT == "bike lane strip":
        d.rounded_rectangle([x + 24, y + 62, x + w - 24, y + 128], 16, fill=(10, 46, 31))
        for i in range(14):
            sx = x + 44 + i * (w - 110) / 13
            d.line([sx, y + 95, sx + 26, y + 95], fill=ACCENT, width=5)
        mx = x + 60 + phase * (w - 140)
        d.ellipse([mx - 20, y + 75, mx + 20, y + 115], fill=ACCENT)
        d.ellipse([mx - 7, y + 88, mx + 7, y + 102], fill=(4, 21, 12))
    elif VARIANT == "footstep path map":
        for i in range(7):
            sx = x + 70 + i * (w - 140) / 6
            sy = y + (58 if i % 2 == 0 else 112)
            on = phase * 7 > i
            d.ellipse([sx - 17, sy - 26, sx + 17, sy + 26],
                      fill=ACCENT if on else (90, 70, 55))
    elif VARIANT == "fuel gauge road":
        d.arc([x + w / 2 - 150, y + 18, x + w / 2 + 150, y + 218], 180, 360, fill=(70, 64, 40), width=20)
        d.arc([x + w / 2 - 150, y + 18, x + w / 2 + 150, y + 218], 180, 180 + 180 * phase, fill=ACCENT, width=20)
        ang = math.radians(180 + 180 * phase)
        nx, ny = x + w / 2 + 118 * math.cos(ang), y + 118 + 118 * math.sin(ang)
        d.line([x + w / 2, y + 118, nx, ny], fill=ACCENT2, width=8)
        d.ellipse([x + w / 2 - 13, y + 105, x + w / 2 + 13, y + 131], fill=ACCENT)
        d.rounded_rectangle([x + 24, y + 158, x + w - 24, y + 180], 8, fill=(8, 8, 8))
        for i in range(16):
            sx = x + 40 + i * (w - 90) / 15
            d.line([sx, y + 169, sx + 22, y + 169], fill=ACCENT, width=4)
    else:
        nodes = 4
        for i in range(nodes):
            sx = x + 80 + i * (w - 160) / (nodes - 1)
            if i < nodes - 1:
                ex = x + 80 + (i + 1) * (w - 160) / (nodes - 1)
                d.line([sx + 30, y + 95, ex - 30, y + 95], fill=ACCENT2, width=6)
            on = phase * nodes > i
            d.ellipse([sx - 30, y + 65, sx + 30, y + 125], outline=ACCENT, width=4,
                      fill=ACCENT if on else PANEL)
            d.ellipse([sx - 8, y + 87, sx + 8, y + 103],
                      fill=(4, 18, 26) if on else ACCENT)


def frame(phase):
    img = Image.new("RGB", (1280, 800), BG)
    d = ImageDraw.Draw(img, "RGBA")
    d.ellipse([900, -260, 1420, 260], fill=ACCENT + (46,))
    d.ellipse([-220, 560, 320, 1020], fill=ACCENT2 + (36,))
    d.rounded_rectangle([56, 48, 1224, 752], 28, fill=PANEL + (235,), outline=(255, 255, 255, 40))
    d.rounded_rectangle([88, 80, 156, 148], 16, fill=BG, outline=ACCENT, width=3)
    d.text((122, 114), "07", font=font(30, True), fill=ACCENT, anchor="mm")
    d.text((180, 88), TITLE, font=font(40, True), fill=TEXT)
    d.text((180, 136), "EN \u00b7 PT \u00b7 ES \u2014 127.0.0.1:18070 \u2014 local only", font=font(21), fill=MUTED)
    for i, code in enumerate(["EN", "PT", "ES"]):
        bx = 1006 + i * 66
        d.rounded_rectangle([bx, 86, bx + 56, 126], 20, fill=ACCENT if i == 0 else (255, 255, 255, 24))
        d.text((bx + 28, 106), code, font=font(19, True),
               fill=(11, 15, 22) if i == 0 else MUTED, anchor="mm")
    hero(d, 88, 176, 1104, phase)
    cw = (1104 - 36) / 4
    for i, (label, value) in enumerate(CARDS):
        cx = 88 + i * (cw + 12)
        d.rounded_rectangle([cx, 404, cx + cw, 560], 20, fill=(255, 255, 255, 16),
                            outline=(255, 255, 255, 36))
        d.text((cx + 22, 436), value, font=font(38, True), fill=ACCENT)
        d.text((cx + 22, 496), label, font=font(20), fill=MUTED)
        bw = max(14.0, (cw - 44) * min(1.0, phase * 1.4))
        d.rounded_rectangle([cx + 22, 528, cx + 22 + bw, 540], 6, fill=ACCENT2)
    d.text((88, 606), "Zero dependencies \u00b7 no account \u00b7 no telemetry", font=font(22), fill=MUTED)
    d.rounded_rectangle([88, 648, 330, 706], 29, fill=ACCENT)
    d.text((209, 677), "Calculate", font=font(23, True), fill=(11, 15, 22), anchor="mm")
    return img


def main():
    ASSETS.mkdir(exist_ok=True)
    frame(1.0).save(ASSETS / "print.png")
    frames = [frame(i / 11) for i in range(12)]
    frames[0].save(ASSETS / "demo.gif", save_all=True, append_images=frames[1:],
                   duration=140, loop=0)
    print("assets/print.png + assets/demo.gif")


if __name__ == "__main__":
    main()
