#!/usr/bin/env python3
"""Makes assets/fonts/ClockNumerals.ttf, the big numbers of the clock, with fontTools:

    tools/numerals.py MPLUSRounded1c-Bold.ttf assets/fonts/ClockNumerals.ttf

The font is M PLUS Rounded 1c Bold from github.com/google/fonts (ofl/mplusrounded1c). Only ASCII is kept,
its digits are 0.65 of the text size wide, the colon and the dot are closer to them, and a line is
centred on the digits.
"""
import sys

from fontTools import subset
from fontTools.pens.boundsPen import BoundsPen
from fontTools.ttLib import TTFont
from fontTools.ttLib.scaleUpem import scale_upem

WIDE = 650  # of a digit, in thousandths of the text size
CLOSE = 300  # the most that a colon or a dot takes, before scaling
MIDDLE = -17  # where the middle of a line is, from the middle of the digits

source, target = sys.argv[1:]
font = TTFont(source)
options = subset.Options(layout_features=[], name_IDs=["*"], notdef_outline=True, hinting=False)
only = subset.Subsetter(options)
only.populate(unicodes=[*range(32, 127), 0x2002])
only.subset(font)

scale_upem(font, 1000)
glyphs = font.getBestCmap()
for c in ":.":
    glyph = glyphs[ord(c)]
    wide, left = font["hmtx"][glyph]
    less = max(wide - CLOSE, 0)
    font["hmtx"][glyph] = (wide - less, left - less // 2)
    outline = font["glyf"][glyph]
    outline.coordinates.translate((-(less // 2), 0))
    outline.recalcBounds(font["glyf"])

scale_upem(font, round(1000 * WIDE / font["hmtx"][glyphs[ord("0")]][0]))
font["head"].unitsPerEm = 1000

pen = BoundsPen(font.getGlyphSet())
font.getGlyphSet()[glyphs[ord("0")]].draw(pen)
middle = round((pen.bounds[1] + pen.bounds[3]) / 2) + MIDDLE
up, down = middle + 550, middle - 550
font["hhea"].ascent, font["hhea"].descent, font["hhea"].lineGap = up, down, 0
os2 = font["OS/2"]
os2.sTypoAscender, os2.sTypoDescender, os2.sTypoLineGap = up, down, 0
os2.usWinAscent, os2.usWinDescent = up, max(-down, 0)
font.save(target)
