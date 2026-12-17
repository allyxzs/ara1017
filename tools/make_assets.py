#!/usr/bin/env python3
"""Generates assets/print.png and assets/demo.gif (960x540) with PIL.

Scene mirrors the real page: dark premium dashboard, magenta/orange thermal
map of eight clickable fictional district tiles, microclimate card on the
right, EN/PT/ES pills. The animation moves the selection ring district by
district and updates the card, like clicking the tiles.
Data is the agent's fictional demo data (reference date 2026-12-17).
"""
import os

from PIL import Image, ImageDraw, ImageFont

ROOT = os.path.join(os.path.dirname(__file__), "..")
W, H = 960, 540

# name, heat island °C, green %, flood risk, population, albedo
DISTRICTS = [
    ("Polo Industrial", 7.4, 5, 29, 9800, 0.15),
    ("Centro Velho", 6.8, 8, 42, 48200, 0.18),
    ("Estação Norte", 6.1, 10, 51, 39800, 0.19),
    ("Porto Seco", 5.9, 12, 35, 31500, 0.22),
    ("Morro do Vidro", 4.7, 19, 18, 22100, 0.24),
    ("Várzea Baixa", 3.4, 28, 88, 27400, 0.26),
    ("Jardim Córrego", 2.3, 47, 67, 15600, 0.29),
    ("Parque das Figueiras", 1.6, 64, 22, 18900, 0.31),
]


def font(size, bold=False):
    name = "DejaVuSans-Bold.ttf" if bold else "DejaVuSans.ttf"
    path = "/usr/share/fonts/truetype/dejavu/" + name
    if os.path.exists(path):
        return ImageFont.truetype(path, size)
    return ImageFont.load_default()


def heat_pair(heat):
    if heat >= 7:
        return (255, 46, 126), (255, 90, 31)
    if heat >= 6:
        return (233, 30, 156), (255, 46, 126)
    if heat >= 5:
        return (194, 24, 201), (233, 30, 156)
    if heat >= 4:
        return (142, 45, 226), (194, 24, 201)
    if heat >= 3:
        return (91, 61, 240), (142, 45, 226)
    if heat >= 2:
        return (46, 111, 242), (91, 61, 240)
    return (21, 151, 165), (46, 111, 242)


def gradient_tile(size, c1, c2):
    w, h = size
    tile = Image.new("RGB", size)
    px = tile.load()
    for y in range(h):
        for x in range(w):
            t = (x + y) / max(1, w + h)
            px[x, y] = tuple(int(c1[i] + (c2[i] - c1[i]) * t) for i in range(3))
    return tile


def rounded_paste(base, tile, box, radius):
    mask = Image.new("L", tile.size, 0)
    ImageDraw.Draw(mask).rounded_rectangle(
        [0, 0, tile.size[0] - 1, tile.size[1] - 1], radius, fill=255)
    base.paste(tile, (box[0], box[1]), mask)


def scene(selected):
    img = Image.new("RGB", (W, H), (20, 8, 30))
    dr = ImageDraw.Draw(img, "RGBA")
    # ambient glows
    for cx, cy, r, color in [(90, 10, 300, (255, 46, 126, 52)),
                             (900, 30, 280, (255, 106, 26, 48)),
                             (480, 560, 320, (94, 35, 180, 46))]:
        for i in range(r, 0, -18):
            dr.ellipse([cx - i, cy - i, cx + i, cy + i],
                       fill=color[:3] + (10,))
    # header: logo tiles + title + language pills
    for i, (c1, c2) in enumerate([heat_pair(7.4), heat_pair(5.9),
                                  heat_pair(3.4), ((255, 138, 31), (255, 194, 31))]):
        x = 34 + (i % 2) * 26
        y = 30 + (i // 2) * 26
        rounded_paste(img, gradient_tile((22, 22), c1, c2), (x, y), 6)
    dr = ImageDraw.Draw(img, "RGBA")
    dr.text((104, 28), "ARA 1017 · Urban Climate Atlas", font=font(27, True),
            fill=(253, 243, 250))
    dr.text((105, 63), "Heat, green cover and flood risk by district — 127.0.0.1:10170",
            font=font(14), fill=(229, 195, 221))
    for i, label in enumerate(["EN", "PT", "ES"]):
        x = 800 + i * 50
        if i == 0:
            rounded_paste(img, gradient_tile((44, 30), (255, 46, 126), (255, 138, 31)),
                          (x, 36), 15)
            fill = (255, 255, 255)
        else:
            dr.rounded_rectangle([x, 36, x + 44, 66], 15, fill=(255, 255, 255, 18),
                                 outline=(255, 255, 255, 50))
            fill = (229, 195, 221)
        dr.text((x + 22, 51), label, font=font(14, True), fill=fill, anchor="mm")
    dr.rounded_rectangle([34, 96, 470, 124], 14, fill=(255, 138, 31, 34),
                         outline=(255, 138, 31, 120))
    dr.text((48, 110), "Fictional demonstration city — invented data",
            font=font(13), fill=(255, 217, 168), anchor="lm")

    # thermal map card with 4x2 district tiles
    dr.rounded_rectangle([34, 140, 640, 452], 20, fill=(255, 255, 255, 14),
                         outline=(255, 255, 255, 36))
    dr.text((56, 158), "Thermal map of districts", font=font(17, True),
            fill=(253, 243, 250))
    tile_w, tile_h, gap = 134, 118, 12
    for i, (name, heat, green, _flood, _pop, _alb) in enumerate(DISTRICTS):
        x = 56 + (i % 4) * (tile_w + gap)
        y = 192 + (i // 4) * (tile_h + gap)
        c1, c2 = heat_pair(heat)
        rounded_paste(img, gradient_tile((tile_w, tile_h), c1, c2), (x, y), 16)
        dr = ImageDraw.Draw(img, "RGBA")
        if i == selected:
            dr.rounded_rectangle([x - 3, y - 3, x + tile_w + 3, y + tile_h + 3],
                                 19, outline=(255, 255, 255), width=4)
        # wrap long names on two lines
        words, lines, line = name.split(), [], ""
        for word in words:
            if dr.textlength(line + " " + word, font=font(14, True)) > tile_w - 20 and line:
                lines.append(line)
                line = word
            else:
                line = (line + " " + word).strip()
        lines.append(line)
        for j, text in enumerate(lines[:2]):
            dr.text((x + 12, y + 12 + j * 18), text, font=font(14, True),
                    fill=(255, 255, 255))
        dr.text((x + 12, y + tile_h - 58), "+%.1f°C" % heat, font=font(27, True),
                fill=(255, 255, 255))
        dr.text((x + 12, y + tile_h - 24), "Green cover: %d%%" % green,
                font=font(12), fill=(234, 255, 239))

    # microclimate card for the selected district
    name, heat, green, flood, pop, albedo = DISTRICTS[selected]
    dr.rounded_rectangle([662, 140, 926, 452], 20, fill=(255, 255, 255, 14),
                         outline=(255, 255, 255, 36))
    dr.text((686, 158), "Microclimate card", font=font(16, True),
            fill=(253, 243, 250))
    dr.text((686, 188), name, font=font(21, True), fill=(253, 243, 250))
    dr.text((686, 216), "+%.1f°C" % heat, font=font(46, True), fill=(255, 90, 80))
    rows = [("HEAT ISLAND", "+%.1f°C" % heat), ("GREEN COVER", "%d%%" % green),
            ("FLOOD RISK", str(flood)), ("POPULATION", format(pop, ",")),
            ("ALBEDO", "%.2f" % albedo)]
    for i, (label, value) in enumerate(rows):
        y = 292 + i * 31
        dr.text((686, y), label, font=font(11), fill=(217, 184, 212))
        dr.text((902, y - 3), value, font=font(17, True),
                fill=(253, 243, 250), anchor="ra")

    # footer stats strip
    dr.text((34, 486), "8 districts · average heat island +4.77°C · hottest: "
            "Polo Industrial · local and private", font=font(15),
            fill=(217, 184, 212))
    return img


def main():
    os.makedirs(os.path.join(ROOT, "assets"), exist_ok=True)
    scene(0).save(os.path.join(ROOT, "assets", "print.png"))
    frames = [scene(i % len(DISTRICTS)) for i in range(16)]
    frames[0].save(os.path.join(ROOT, "assets", "demo.gif"), save_all=True,
                   append_images=frames[1:], duration=420, loop=0)
    print("print.png and demo.gif generated (960x540, 16 frames)")


if __name__ == "__main__":
    main()
