# The format of `strokes.json`

The fields are documented in the types crate, [`types/src/lib.rs`](../types/src/lib.rs), and in `result/schema/strokes.schema.json`, which the build makes from it.
This file says what spans fields, and why.

## The envelope

```json
{
  "meta": {
    "schema": 1,
    "source": "https://github.com/skishore/makemeahanzi",
    "rev": "…",
    "license": "Arphic-1999",
    "notice": "…"
  },
  "characters": {
    "十": [
      { "outline": "M540 452q216…Z", "median": [[109, 442], [177, 422], …] },
      { "outline": "M484 444q0-2…Z", "median": [[456, 811], [484, 803], …] }
    ]
  }
}
```

`meta` comes first.
`schema` is the schema version, and the major version of the releases that hold it.
A reader rejects a file of another version before it reads any other field, as `chars_makemeahanzi::read` does.
`rev` is the commit of Make Me a Hanzi the strokes are taken from.
The day of the build is in no field, so two builds of one commit are the same file.
`notice` names the source, the fonts it derives from, and every change the build makes, with the day of the commit the build is made from.
The Arphic Public License asks a changed copy for that notice, so the file still says it once it leaves `result/`.

The file is written without spaces or line breaks, as it holds some 24 MB.

## Glyphs and strokes

`characters` holds every glyph of `graphics.txt`, keyed by glyph, in the order of the code points.
Each glyph is a list of its strokes in the order they are written, and each stroke holds its outline and its median together, so the two cannot fall out of step.
A stroke is known by its index in that list, counted from 0.

Both lie in Make Me a Hanzi's square of 1024 units, with the y axis pointing up and the baseline at 900.
To draw a glyph in SVG, flip it: `transform="scale(1, -1) translate(0, -900)"` in a `viewBox` of `0 0 1024 1024`.

`outline` is SVG path data with the commands `M`, `L`, `Q`, `C` and `Z`.
Every point lies on a grid of 4, the nearest multiple of 4 to the point upstream, so a point two strokes share stays shared.
Drawn at 224 and 448 pixels against the originals, each stroke in its own color, no stroke changes its shape.
A command is written relative to the point before (`m`, `l`, `q`, `c`) where that is shorter, and its letter is left out where it repeats:
`M 323 706 Q 325 699 330 690 Q 335 680 338 671` is `M324 708q0-8 8-16 4-12 8-20`.

`median` is the path the brush takes through the stroke, from where it sets down, as whole points.
It is how a stroke is drawn as it is written: a line along the median, clipped to the outline.
