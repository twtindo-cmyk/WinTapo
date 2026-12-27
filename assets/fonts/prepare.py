"""Regenerate the two bundled Google Sans Flex instances with fonttools 4.69.1.

Run only to update the assets. Application builds and playback stay offline.
"""
from hashlib import sha256
from io import BytesIO
from pathlib import Path
from urllib.request import urlopen

from fontTools.ttLib import TTFont
from fontTools.varLib.instancer import instantiateVariableFont

REVISION = "fa826bb2a3e26df8c1bee99351fc0d039aeed7d2"
SOURCE = f"https://raw.githubusercontent.com/google/fonts/{REVISION}/ofl/googlesansflex/"
ROOT = Path(__file__).resolve().parent


def fetch(name, digest):
    with urlopen(SOURCE + name, timeout=60) as response:
        data = response.read()
    if sha256(data).hexdigest() != digest:
        raise ValueError(f"Unexpected Google Fonts file {name}")
    return data


def main():
    source = fetch("GoogleSansFlex%5BROND,opsz,slnt,wdth,wght%5D.ttf",
                   "a9ac770798857d5e8ac593ced42b22e40a7c08cec98319f92b0eccc2783a77ba")
    ofl = fetch("OFL.txt", "fc13d69f63e36d284b6e383d4d1463d8ad404f0aa065e57cf961252d51063137")
    (ROOT.parent.parent / "licenses" / "GoogleSansFlex-OFL.txt").write_bytes(ofl)
    for weight, name in [(400, "Regular"), (600, "SemiBold")]:
        font = TTFont(BytesIO(source), recalcTimestamp=False)
        axes = {axis.axisTag: axis.defaultValue for axis in font["fvar"].axes}
        axes["wght"] = weight
        static = instantiateVariableFont(font, axes, updateFontNames=True)
        static.recalcTimestamp = False
        dest = ROOT / f"GoogleSansFlex-{name}.ttf"
        static.save(dest)
        check = TTFont(dest)
        assert check["OS/2"].usWeightClass == weight and "fvar" not in check
        assert set(check.getBestCmap()) == set(font.getBestCmap())
        print(dest.name, sha256(dest.read_bytes()).hexdigest())


if __name__ == "__main__":
    main()
