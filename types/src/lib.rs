//! The types of the chars-makemeahanzi dataset: how every glyph of Make Me a
//! Hanzi is written, stroke by stroke, with the outline of each stroke and
//! the path its brush takes.
//!
//! [`read`] reads `strokes.json` of a build and rejects a file of another
//! [`SCHEMA`].

use std::collections::BTreeMap;
use std::fmt;
use std::path::{Path, PathBuf};

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// The schema version this crate reads and writes, the major version of the
/// releases that hold it.
pub const SCHEMA: u32 = 1;

/// `strokes.json`: the strokes of every glyph.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Strokes {
    pub meta: Meta,
    /// The strokes of every glyph, in the order they are written, keyed by
    /// glyph.
    pub characters: BTreeMap<char, Vec<Stroke>>,
}

/// Where the data comes from, under which license, and what the build
/// changed.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Meta {
    /// The schema version of the file. A reader rejects a file of another.
    pub schema: u32,
    /// The address of the repository the strokes were taken from.
    pub source: String,
    /// The commit of that repository.
    pub rev: String,
    /// The license of the file, as an SPDX expression.
    pub license: String,
    /// The source, the fonts it derives from, and every change the build
    /// made, with the day of the change, as the Arphic Public License asks.
    pub notice: String,
}

/// One stroke of a glyph.
///
/// Both lie in a square of 1024 units with the y axis pointing up and the
/// baseline at 900, as Make Me a Hanzi draws them.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Stroke {
    /// The outline of the stroke as SVG path data, with the commands `M`,
    /// `L`, `Q`, `C` and `Z` and their relative forms. Every point lies on a
    /// grid of 4.
    pub outline: String,
    /// The path the brush takes, from where it sets down, as points.
    pub median: Vec<[i32; 2]>,
}

/// The JSON Schema of `strokes.json`.
pub fn schema() -> schemars::Schema {
    schemars::schema_for!(Strokes)
}

/// Reads `strokes.json` at `path`.
///
/// # Errors
///
/// When the file cannot be read, holds another schema version than
/// [`SCHEMA`], or is not a dataset of this schema.
pub fn read(path: impl AsRef<Path>) -> Result<Strokes, Error> {
    let path = path.as_ref();
    let at = |kind| Error {
        path: path.to_path_buf(),
        kind,
    };
    let bytes = std::fs::read(path).map_err(|err| at(ErrorKind::Io(err)))?;
    match serde_json::from_slice::<Probe>(&bytes) {
        Ok(Probe {
            meta: ProbeMeta { schema },
        }) if schema == SCHEMA => {}
        Ok(Probe {
            meta: ProbeMeta { schema },
        }) => return Err(at(ErrorKind::Schema(Some(schema)))),
        Err(err) if err.is_data() => return Err(at(ErrorKind::Schema(None))),
        Err(err) => return Err(at(ErrorKind::Json(err))),
    }
    serde_json::from_slice(&bytes).map_err(|err| at(ErrorKind::Json(err)))
}

#[derive(Deserialize)]
struct Probe {
    meta: ProbeMeta,
}

#[derive(Deserialize)]
struct ProbeMeta {
    schema: u32,
}

/// Why a file could not be read.
#[derive(Debug)]
pub struct Error {
    path: PathBuf,
    kind: ErrorKind,
}

#[derive(Debug)]
enum ErrorKind {
    Io(std::io::Error),
    Schema(Option<u32>),
    Json(serde_json::Error),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let path = self.path.display();
        match &self.kind {
            ErrorKind::Io(err) => write!(f, "reading {path}: {err}"),
            ErrorKind::Schema(Some(found)) => write!(
                f,
                "{path} holds schema {found}, and this reader reads schema {SCHEMA}, \
                 the one of the chars-makemeahanzi releases {SCHEMA}.x.y"
            ),
            ErrorKind::Schema(None) => write!(
                f,
                "{path} names no schema in `meta.schema`, and this reader reads schema \
                 {SCHEMA}, the one of the chars-makemeahanzi releases {SCHEMA}.x.y"
            ),
            ErrorKind::Json(err) => write!(f, "{path} is no chars-makemeahanzi dataset: {err}"),
        }
    }
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match &self.kind {
            ErrorKind::Io(err) => Some(err),
            ErrorKind::Json(err) => Some(err),
            ErrorKind::Schema(_) => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn file(name: &str, text: &str) -> PathBuf {
        let path = std::env::temp_dir().join(format!(
            "chars-makemeahanzi-{}-{name}.json",
            std::process::id()
        ));
        std::fs::write(&path, text).unwrap();
        path
    }

    const META: &str = r#""source":"s","rev":"r","license":"Arphic-1999","notice":"n""#;

    #[test]
    fn reads_a_dataset_of_its_schema() {
        let strokes = read(file(
            "dataset",
            &format!(
                r#"{{"meta":{{"schema":1,{META}}},"characters":{{"一":[{{"outline":"M100 400h800Z","median":[[100,400],[900,400]]}}]}}}}"#
            ),
        ))
        .unwrap();
        assert_eq!(
            strokes.characters[&'一'],
            [Stroke {
                outline: "M100 400h800Z".to_owned(),
                median: vec![[100, 400], [900, 400]],
            }]
        );
    }

    #[test]
    fn rejects_another_schema_before_reading_further() {
        let err = read(file("schema-2", r#"{"meta":{"schema":2},"glyphs":[]}"#)).unwrap_err();
        assert!(matches!(err.kind, ErrorKind::Schema(Some(2))), "{err}");
        assert!(err.to_string().contains("releases 1.x.y"), "{err}");
    }

    #[test]
    fn rejects_a_file_without_schema() {
        let err = read(file("no-schema", r#"{"characters":{}}"#)).unwrap_err();
        assert!(matches!(err.kind, ErrorKind::Schema(None)), "{err}");
    }

    #[test]
    fn rejects_unknown_fields() {
        let err = read(file(
            "unknown-field",
            &format!(
                r#"{{"meta":{{"schema":1,{META}}},"characters":{{"一":[{{"outline":"M0 0Z","median":[],"width":3}}]}}}}"#
            ),
        ))
        .unwrap_err();
        assert!(matches!(err.kind, ErrorKind::Json(_)), "{err}");
    }
}
