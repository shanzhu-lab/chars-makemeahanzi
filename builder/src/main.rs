mod graphics;
mod notice;

use std::collections::BTreeMap;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use chars_makemeahanzi::{Meta, SCHEMA, Strokes};

const LICENSE: &str = "Arphic-1999";
const CODE: [&str; 2] = ["MIT", "Apache-2.0"];

fn main() -> ExitCode {
    match run(&std::env::args().skip(1).collect::<Vec<_>>()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            let _ = writeln!(std::io::stderr(), "chars-makemeahanzi-builder: {err}");
            ExitCode::FAILURE
        }
    }
}

fn run(args: &[String]) -> Result<(), String> {
    let (command, flags) = args.split_first().ok_or_else(usage)?;
    let mut flags = Flags::parse(flags)?;
    match command.as_str() {
        "build" => {
            let makemeahanzi = flags.path("makemeahanzi")?;
            let rev = flags.take("rev")?;
            let licenses = flags.path("licenses")?;
            let day = flags.take("day")?;
            let out = flags.path("out")?;
            flags.done()?;
            build(&makemeahanzi, &rev, &licenses, &day, &out)
        }
        "check" => {
            let result = flags.path("result")?;
            flags.done()?;
            check(&result)
        }
        _ => Err(usage()),
    }
}

fn usage() -> String {
    "usage: chars-makemeahanzi-builder build --makemeahanzi DIR --rev COMMIT --licenses DIR \
     --day YYYY-MM-DD --out DIR\n       \
     chars-makemeahanzi-builder check --result DIR"
        .to_owned()
}

fn build(
    makemeahanzi: &Path,
    rev: &str,
    licenses: &Path,
    day: &str,
    out: &Path,
) -> Result<(), String> {
    if !is_day(day) {
        return Err(format!("--day {day} is no day of the form YYYY-MM-DD"));
    }
    if rev.len() != 40 || !rev.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err(format!("--rev {rev} is no commit"));
    }
    let characters = graphics::parse(&read_to_string(&makemeahanzi.join("graphics.txt"))?)?;
    let glyphs = characters.len();
    let strokes = Strokes {
        meta: Meta {
            schema: SCHEMA,
            source: graphics::URL.to_owned(),
            rev: rev.to_owned(),
            license: LICENSE.to_owned(),
            notice: notice::meta(rev, day),
        },
        characters,
    };
    create_dir(&out.join("schema"))?;
    create_dir(&out.join("LICENSES"))?;
    write(&out.join("strokes.json"), &compact_json(&strokes)?)?;
    write(
        &out.join("schema/strokes.schema.json"),
        &json(&chars_makemeahanzi::schema())?,
    )?;
    write(&out.join("NOTICE.md"), &notice::markdown(rev, day, glyphs))?;
    for license in std::iter::once(LICENSE).chain(CODE) {
        let name = format!("{license}.txt");
        write(
            &out.join("LICENSES").join(&name),
            &read_to_string(&licenses.join(&name))?,
        )?;
    }
    Ok(())
}

fn check(result: &Path) -> Result<(), String> {
    chars_makemeahanzi::read(result.join("strokes.json")).map_err(|err| err.to_string())?;
    let schema = read_to_string(&result.join("schema/strokes.schema.json"))?;
    if schema != json(&chars_makemeahanzi::schema())? {
        return Err("schema/strokes.schema.json is not the schema of the types crate".to_owned());
    }
    Ok(())
}

struct Flags(BTreeMap<String, String>);

impl Flags {
    fn parse(args: &[String]) -> Result<Self, String> {
        let mut flags = BTreeMap::new();
        let mut args = args.iter();
        while let Some(flag) = args.next() {
            let name = flag
                .strip_prefix("--")
                .ok_or_else(|| format!("{flag} is no flag\n{}", usage()))?;
            let value = args
                .next()
                .ok_or_else(|| format!("{flag} has no value\n{}", usage()))?;
            if flags.insert(name.to_owned(), value.clone()).is_some() {
                return Err(format!("{flag} is given twice"));
            }
        }
        Ok(Self(flags))
    }

    fn take(&mut self, name: &str) -> Result<String, String> {
        self.0
            .remove(name)
            .ok_or_else(|| format!("--{name} is missing\n{}", usage()))
    }

    fn path(&mut self, name: &str) -> Result<PathBuf, String> {
        self.take(name).map(PathBuf::from)
    }

    fn done(self) -> Result<(), String> {
        match self.0.keys().next() {
            Some(name) => Err(format!("--{name} is no flag of this command\n{}", usage())),
            None => Ok(()),
        }
    }
}

fn is_day(day: &str) -> bool {
    let bytes = day.as_bytes();
    bytes.len() == 10
        && bytes.iter().enumerate().all(|(index, byte)| match index {
            4 | 7 => *byte == b'-',
            _ => byte.is_ascii_digit(),
        })
}

fn json(value: &impl serde::Serialize) -> Result<String, String> {
    serde_json::to_string_pretty(value)
        .map(|text| text + "\n")
        .map_err(|err| err.to_string())
}

fn compact_json(value: &impl serde::Serialize) -> Result<String, String> {
    serde_json::to_string(value)
        .map(|text| text + "\n")
        .map_err(|err| err.to_string())
}

fn read_to_string(path: &Path) -> Result<String, String> {
    std::fs::read_to_string(path).map_err(|err| format!("reading {}: {err}", path.display()))
}

fn write(path: &Path, text: &str) -> Result<(), String> {
    std::fs::write(path, text).map_err(|err| format!("writing {}: {err}", path.display()))
}

fn create_dir(path: &Path) -> Result<(), String> {
    std::fs::create_dir_all(path).map_err(|err| format!("creating {}: {err}", path.display()))
}
