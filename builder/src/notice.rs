use std::fmt::Write;

use crate::graphics::URL;
use crate::{CODE, LICENSE};

const REPOSITORY: &str = "https://github.com/shanzhu-lab/chars-makemeahanzi";

const FONTS: &str = "the fonts AR PL KaitiM GB and AR PL UKai ((c) 1999 Arphic Technology \
                     Co., Ltd.)";

const CHANGES: [&str; 5] = [
    "every point of the outlines is moved to the nearest multiple of 4 in their square of \
     1024, by 2 at most",
    "the outlines are written with relative coordinates where that is shorter, and without \
     needless spaces or repeated commands",
    "every point of the medians is rounded to the nearest whole",
    "the outline and the median of each stroke are kept together",
    "the glyphs are keyed by glyph, in the order of their code points",
];

fn source(rev: &str) -> String {
    format!(
        "the file graphics.txt of Make Me a Hanzi by Shaunak Kishore ({URL}, commit {rev}), which derives it from {FONTS}"
    )
}

pub(crate) fn meta(rev: &str, day: &str) -> String {
    format!(
        "Taken from {}. Changed by chars-makemeahanzi ({REPOSITORY}) on {day}: {}. \
         Distributed under the Arphic Public License ({LICENSE}), whose text goes with this \
         file.",
        source(rev),
        CHANGES.join("; ")
    )
}

pub(crate) fn markdown(rev: &str, day: &str, glyphs: usize) -> String {
    let mut changes = String::new();
    for change in CHANGES {
        let _ = writeln!(changes, "  - {}.", capitalize(change));
    }
    let code: Vec<String> = CODE.iter().map(|license| link(license)).collect();
    format!(
        "# Notice\n\
         \n\
         ## `strokes.json`\n\
         \n\
         The strokes of the {glyphs} glyphs of Make Me a Hanzi, each with its outline and its \
         median.\n\
         \n\
         - Source: {}.\n\
         - Author: Shaunak Kishore, after the outlines of Arphic Technology Co., Ltd.\n\
         - License: the Arphic Public License, {}.\n\
         - Changed by chars-makemeahanzi on {day}:\n\
         {changes}\
         \n\
         ## `schema/strokes.schema.json`\n\
         \n\
         The JSON Schema of `strokes.json`, made from the types of {REPOSITORY}.\n\
         \n\
         - License: `MIT OR Apache-2.0`, {}, the license of the code of {REPOSITORY}.\n",
        capitalize(&source(rev)),
        link(LICENSE),
        code.join(" or "),
    )
}

fn link(license: &str) -> String {
    format!("[`{license}`](LICENSES/{license}.txt)")
}

fn capitalize(text: &str) -> String {
    let mut chars = text.chars();
    chars.next().map_or_else(String::new, |first| {
        first.to_uppercase().chain(chars).collect()
    })
}
