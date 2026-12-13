#!/bin/zsh
# The launcher icon (an adaptive icon's background layer, 108 dp) for each density, from
# assets/branding/hamster-source.png, full bleed like iOS's: the artwork fills 84 of the 108 dp on
# the paper's colour, so the 72 dp a launcher's mask shows keeps the ears and the body runs off
# the edges. Also the splash icon (Android 12+, 240 dp with the art in the middle 160) and the
# 512 px store icon.
set -e
root=${0:A:h}/../..; res=${0:A:h}/app/src/main/res; src=$root/assets/branding/hamster-source.png
python3 - "$src" "$res" <<'PY'
import sys
from PIL import Image
src, res = sys.argv[1], sys.argv[2]
paper = (244, 241, 237)
art = Image.open(src).convert("RGB")
def layer(px, inner):
    im = Image.new("RGB", (px, px), paper)
    a = art.resize((inner, inner), Image.LANCZOS)
    im.paste(a, ((px - inner) // 2, (px - inner) // 2))
    return im
import os
for name, k in [("mdpi", 1), ("hdpi", 1.5), ("xhdpi", 2), ("xxhdpi", 3), ("xxxhdpi", 4)]:
    d = f"{res}/mipmap-{name}"; os.makedirs(d, exist_ok=True)
    layer(round(108 * k), round(84 * k)).save(f"{d}/ic_launcher_background.png", optimize=True)
    # The splash: the art masked to a circle by the system, so whole art in the middle.
    sp = Image.new("RGB", (round(240 * k), round(240 * k)), paper)
    a = art.resize((round(160 * k), round(160 * k)), Image.LANCZOS)
    sp.paste(a, ((sp.width - a.width) // 2,) * 2)
    os.makedirs(f"{res}/drawable-{name}", exist_ok=True)
    sp.save(f"{res}/drawable-{name}/splash_icon.png", optimize=True)
layer(512, 512).save(f"{res}/../../../../store-icon-512.png", optimize=True)
PY
