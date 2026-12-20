use std::collections::BTreeMap;

use chars_makemeahanzi::Stroke;
use serde::Deserialize;

pub(crate) const URL: &str = "https://github.com/skishore/makemeahanzi";

const GRID: i32 = 4;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Line {
    character: String,
    strokes: Vec<String>,
    medians: Vec<Vec<[f64; 2]>>,
}

pub(crate) fn parse(text: &str) -> Result<BTreeMap<char, Vec<Stroke>>, String> {
    let mut glyphs = BTreeMap::new();
    for (index, line) in text.lines().enumerate() {
        let at = |err: String| format!("graphics.txt, line {}: {err}", index + 1);
        let line: Line = serde_json::from_str(line).map_err(|err| at(err.to_string()))?;
        let mut chars = line.character.chars();
        let (Some(glyph), None) = (chars.next(), chars.next()) else {
            return Err(at(format!("{:?} is not one character", line.character)));
        };
        if line.strokes.is_empty() {
            return Err(at(format!("{glyph} has no strokes")));
        }
        if line.strokes.len() != line.medians.len() {
            return Err(at(format!(
                "{glyph} has {} strokes and {} medians",
                line.strokes.len(),
                line.medians.len()
            )));
        }
        let strokes = line
            .strokes
            .iter()
            .zip(&line.medians)
            .enumerate()
            .map(|(number, (outline, median))| {
                let at = |err: String| at(format!("{glyph}, stroke {number}: {err}"));
                if median.is_empty() {
                    return Err(at("the median has no points".to_owned()));
                }
                Ok(Stroke {
                    outline: compact(outline).map_err(at)?,
                    median: median
                        .iter()
                        .map(|&[x, y]| Ok([whole(x).map_err(at)?, whole(y).map_err(at)?]))
                        .collect::<Result<_, String>>()?,
                })
            })
            .collect::<Result<Vec<_>, String>>()?;
        if glyphs.insert(glyph, strokes).is_some() {
            return Err(at(format!("{glyph} comes twice")));
        }
    }
    Ok(glyphs)
}

fn on_grid(coordinate: f64) -> Result<i32, String> {
    let grid = f64::from(GRID);
    to_i32(
        ((coordinate + grid / 2.0) / grid).floor() * grid,
        coordinate,
    )
}

fn whole(coordinate: f64) -> Result<i32, String> {
    to_i32(coordinate.round(), coordinate)
}

fn to_i32(rounded: f64, coordinate: f64) -> Result<i32, String> {
    if !(-4096.0..=4096.0).contains(&rounded) {
        return Err(format!("{coordinate} lies outside the square"));
    }
    #[expect(
        clippy::cast_possible_truncation,
        reason = "the coordinate is whole and lies within ±4096"
    )]
    Ok(rounded as i32)
}

pub(crate) fn compact(path: &str) -> Result<String, String> {
    let mut out = String::new();
    let mut prev = ' ';
    let (mut x, mut y, mut sx, mut sy) = (0, 0, 0, 0);
    for (command, args) in commands(path)? {
        if command == 'Z' {
            if !args.trim().is_empty() {
                return Err(format!("Z takes no numbers in {path:?}"));
            }
            out.push('Z');
            (x, y, prev) = (sx, sy, 'Z');
            continue;
        }
        let arity = match command {
            'M' | 'L' => 2,
            'Q' => 4,
            _ => 6,
        };
        let points = args
            .split_whitespace()
            .map(|n| {
                n.parse::<f64>()
                    .map_err(|_| format!("{n:?} is no number in {path:?}"))
                    .and_then(|n| on_grid(n).map_err(|err| format!("{err} in {path:?}")))
            })
            .collect::<Result<Vec<_>, _>>()?;
        if points.len() != arity {
            return Err(format!(
                "{command} takes {arity} numbers, not {}, in {path:?}",
                points.len()
            ));
        }
        let absolute = numbers(points.iter().copied());
        let relative = numbers(
            points
                .iter()
                .enumerate()
                .map(|(i, n)| n - if i % 2 == 1 { y } else { x }),
        );
        let (letter, body) = if relative.len() < absolute.len() {
            (command.to_ascii_lowercase(), relative)
        } else {
            (command, absolute)
        };
        if letter == prev && !matches!(letter, 'M' | 'm') {
            if !body.starts_with('-') {
                out.push(' ');
            }
        } else {
            out.push(letter);
        }
        out.push_str(&body);
        prev = letter;
        (x, y) = (points[arity - 2], points[arity - 1]);
        if command == 'M' {
            (sx, sy) = (x, y);
        }
    }
    Ok(out)
}

fn commands(path: &str) -> Result<Vec<(char, &str)>, String> {
    let starts: Vec<(usize, char)> = path
        .char_indices()
        .filter(|(_, c)| matches!(c, 'M' | 'L' | 'Q' | 'C' | 'Z'))
        .collect();
    match starts.first() {
        Some(&(0, 'M')) => {}
        _ => return Err(format!("{path:?} does not start with M")),
    }
    if let Some(c) = path.chars().find(|c| {
        !(c.is_ascii_digit() || matches!(c, ' ' | '-' | '.' | 'M' | 'L' | 'Q' | 'C' | 'Z'))
    }) {
        return Err(format!(
            "{c:?} is no part of a path of M, L, Q, C and Z in {path:?}"
        ));
    }
    Ok(starts
        .iter()
        .enumerate()
        .map(|(i, &(start, command))| {
            let end = starts.get(i + 1).map_or(path.len(), |&(end, _)| end);
            (command, &path[start + 1..end])
        })
        .collect())
}

fn numbers(ns: impl Iterator<Item = i32>) -> String {
    let mut out = String::new();
    for (i, n) in ns.enumerate() {
        if i > 0 && n >= 0 {
            out.push(' ');
        }
        out.push_str(&n.to_string());
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn writes_points_on_the_grid_and_relative_where_shorter() {
        assert_eq!(
            compact("M 323 706 Q 325 699 330 690 Q 335 680 338 671").unwrap(),
            "M324 708q0-8 8-16 4-12 8-20"
        );
    }

    #[test]
    fn rounds_negative_coordinates_down_as_well() {
        assert_eq!(compact("M -61 -63 L -58 -1 Z").unwrap(), "M-60-64l4 64Z");
    }

    #[test]
    fn a_path_returns_to_its_start_after_z() {
        assert_eq!(
            compact("M 100 100 L 200 100 Z M 104 104 L 108 108 Z").unwrap(),
            "M100 100l100 0Zm4 4l4 4Z"
        );
    }

    #[test]
    fn moves_a_point_between_whole_numbers_to_the_grid() {
        assert_eq!(compact("M 436 521.5 L 1.9 -2.1").unwrap(), "M436 520L0-4");
    }

    #[test]
    fn rejects_what_it_cannot_write_again() {
        assert!(compact("L 1 2").is_err());
        assert!(compact("M 1e3 2").is_err());
        assert!(compact("M 1 2 3").is_err());
        assert!(compact("M 1 2 H 4").is_err());
    }

    #[test]
    fn reads_a_glyph_and_rounds_its_medians() {
        let glyphs = parse(
            r#"{"character":"十","strokes":["M 1 2 Z","M 3 4 Z"],"medians":[[[10,400],[900,400]],[[500.4,799.5],[500,0]]]}"#,
        )
        .unwrap();
        assert_eq!(
            glyphs[&'十'],
            [
                Stroke {
                    outline: "M0 4Z".to_owned(),
                    median: vec![[10, 400], [900, 400]],
                },
                Stroke {
                    outline: "M4 4Z".to_owned(),
                    median: vec![[500, 800], [500, 0]],
                },
            ]
        );
    }

    #[test]
    fn rejects_a_glyph_that_does_not_hold_together() {
        let ten =
            r#"{"character":"十","strokes":["M 1 2 Z","M 3 4 Z"],"medians":[[[1,2]],[[3,4]]]}"#;
        assert!(
            parse(&format!("{ten}\n{ten}"))
                .unwrap_err()
                .contains("line 2")
        );
        assert!(parse(&ten.replace(r#","M 3 4 Z""#, "")).is_err());
        assert!(parse(&ten.replace("[[3,4]]", "[]")).is_err());
        assert!(parse(&ten.replace("十", "十一")).is_err());
        assert!(parse(&ten.replace(r#""character""#, r#""radical":1,"character""#)).is_err());
    }
}
