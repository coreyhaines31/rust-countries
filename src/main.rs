//! The `countries` command-line tool over the `countries` library.

use std::io::{self, Write};
use std::process::ExitCode;

use countries::{Country, FindSubdivisionError, Subdivision};

const USAGE: &str = "\
countries: look up ISO 3166 countries and subdivisions (data: Unicode CLDR)

Usage:
  countries resolve <country>                 the country for a code, name or alias
  countries info <country>                    the country record, its aliases and subdivision count
  countries list                              every country
  countries subdivisions <country>            the country's ISO 3166-2 subdivisions
  countries subdivision <code>                one subdivision by code, such as US-CA
  countries subdivision <country> <name>      one subdivision by name or code within a country

Options:
  --json       print JSON instead of text
  -h, --help   print this help
  --version    print the version and data version

A <country> is an alpha-2, alpha-3 or numeric code or an English name; quote
names with spaces or pass them as several words. Exit status: 0 found,
1 not found, 2 bad usage.";

const VERSION: &str = env!("CARGO_PKG_VERSION");

/// Exit status for a lookup that found nothing.
const NOT_FOUND: u8 = 1;
/// Exit status for bad usage.
const USAGE_ERROR: u8 = 2;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args_os()
        .skip(1)
        .map(|a| a.to_string_lossy().into_owned())
        .collect();
    let status = run(&args, &mut io::stdout().lock(), &mut io::stderr().lock());
    ExitCode::from(status)
}

/// Runs the tool on `args` (without the program name), writing to `out` and
/// `err`, and returns its exit status.
fn run(args: &[String], out: &mut dyn Write, err: &mut dyn Write) -> u8 {
    let mut json = false;
    let mut help = false;
    let mut version = false;
    let mut words: Vec<&str> = Vec::new();
    for a in args {
        match a.as_str() {
            "--json" => json = true,
            "-h" | "--help" => help = true,
            "--version" => version = true,
            _ if a.starts_with('-') && a.len() > 1 && !is_number(a) => {
                return usage_error(err, &format!("unknown option: {a}"));
            }
            _ => words.push(a),
        }
    }
    if help || words.first() == Some(&"help") {
        return emit(out, USAGE);
    }
    if version {
        let text = if json {
            format!(
                "{{\"version\":{},\"data\":{}}}\n",
                quote(VERSION),
                quote(countries::DATA_VERSION)
            )
        } else {
            format!("countries {VERSION} ({})\n", countries::DATA_VERSION)
        };
        return emit(out, &text);
    }
    let Some(&cmd) = words.first() else {
        return usage_error(err, "missing command");
    };
    let rest = words[1..].join(" ");
    match cmd {
        "resolve" | "info" => {
            if rest.trim_ascii().is_empty() {
                return usage_error(err, &format!("{cmd} needs a country"));
            }
            match countries::resolve(&rest) {
                Ok(c) if cmd == "resolve" => {
                    let line = if json {
                        country_json(&c)
                    } else {
                        country_line(&c)
                    };
                    emit(out, &format!("{line}\n"))
                }
                Ok(c) => emit(out, &info(&c, json)),
                Err(e) => not_found(out, err, "unknown_country", &e.input, "", json, &e),
            }
        }
        "list" => {
            if words.len() > 1 {
                return usage_error(err, "list takes no arguments");
            }
            let text = if json {
                let items: Vec<String> = countries::list().iter().map(country_json).collect();
                format!("[{}]\n", items.join(","))
            } else {
                countries::list()
                    .iter()
                    .map(|c| country_line(c) + "\n")
                    .collect()
            };
            emit(out, &text)
        }
        "subdivisions" => {
            if rest.trim_ascii().is_empty() {
                return usage_error(err, "subdivisions needs a country");
            }
            let c = match countries::resolve(&rest) {
                Ok(c) => c,
                Err(e) => return not_found(out, err, "unknown_country", &e.input, "", json, &e),
            };
            let subs = countries::subdivisions(c.alpha2).unwrap_or_default();
            let text = if json {
                let items: Vec<String> = subs.iter().map(subdivision_json).collect();
                format!(
                    "{{\"country\":{},\"count\":{},\"subdivisions\":[{}]}}\n",
                    quote(c.alpha2),
                    subs.len(),
                    items.join(",")
                )
            } else {
                subs.iter().map(|s| subdivision_line(s) + "\n").collect()
            };
            emit(out, &text)
        }
        "subdivision" => {
            if words.len() < 2 {
                return usage_error(err, "subdivision needs a code, or a country and a name");
            }
            let found = if words.len() == 2 {
                countries::subdivision(words[1]).map_err(FindSubdivisionError::from)
            } else {
                countries::find_subdivision(words[1], &words[2..].join(" "))
            };
            match found {
                Ok(s) if json => emit(out, &format!("{}\n", subdivision_json(&s))),
                Ok(s) => emit(out, &subdivision_detail(&s)),
                Err(FindSubdivisionError::UnknownCountry(e)) => {
                    not_found(out, err, "unknown_country", &e.input, "", json, &e)
                }
                Err(FindSubdivisionError::UnknownSubdivision(e)) => not_found(
                    out,
                    err,
                    "unknown_subdivision",
                    &e.input,
                    &e.replaced_by,
                    json,
                    &e,
                ),
                Err(FindSubdivisionError::AmbiguousSubdivision(e)) => {
                    if json {
                        let _ = emit(
                            out,
                            &format!(
                                "{{\"error\":\"ambiguous_subdivision\",\"input\":{},\"codes\":{}}}\n",
                                quote(&e.input),
                                quote(&e.codes)
                            ),
                        );
                    } else {
                        let _ = writeln!(err, "countries: {e}");
                    }
                    NOT_FOUND
                }
            }
        }
        _ => usage_error(err, &format!("unknown command: {cmd}")),
    }
}

fn info(c: &Country, json: bool) -> String {
    let names = countries::aliases(c.alpha2);
    let count = countries::subdivisions(c.alpha2).map_or(0, |s| s.len());
    if json {
        let names: Vec<String> = names.iter().map(|n| quote(n)).collect();
        return format!(
            "{{\"alpha2\":{},\"alpha3\":{},\"numeric\":{},\"name\":{},\"aliases\":[{}],\"subdivision_count\":{count}}}\n",
            quote(c.alpha2),
            quote(c.alpha3),
            quote(c.numeric),
            quote(c.name),
            names.join(",")
        );
    }
    format!(
        "alpha2:       {}\nalpha3:       {}\nnumeric:      {}\nname:         {}\naliases:      {}\nsubdivisions: {count}\n",
        c.alpha2,
        c.alpha3,
        c.numeric,
        c.name,
        names.join(", ")
    )
}

fn country_line(c: &Country) -> String {
    format!("{}\t{}\t{}\t{}", c.alpha2, c.alpha3, c.numeric, c.name)
}

fn country_json(c: &Country) -> String {
    format!(
        "{{\"alpha2\":{},\"alpha3\":{},\"numeric\":{},\"name\":{}}}",
        quote(c.alpha2),
        quote(c.alpha3),
        quote(c.numeric),
        quote(c.name)
    )
}

fn subdivision_line(s: &Subdivision) -> String {
    if s.parent.is_empty() {
        format!("{}\t{}", s.code, s.name)
    } else {
        format!("{}\t{}\t{}", s.code, s.name, s.parent)
    }
}

fn subdivision_detail(s: &Subdivision) -> String {
    let mut out = format!(
        "code:    {}\nname:    {}\ncountry: {}\n",
        s.code, s.name, s.country
    );
    if !s.parent.is_empty() {
        out.push_str(&format!("parent:  {}\n", s.parent));
    }
    out
}

fn subdivision_json(s: &Subdivision) -> String {
    format!(
        "{{\"code\":{},\"name\":{},\"country\":{},\"parent\":{}}}",
        quote(s.code),
        quote(s.name),
        quote(s.country),
        quote(s.parent)
    )
}

/// Reports a failed lookup: a JSON error on `out` with `--json`, otherwise
/// `message` on `err`.
fn not_found(
    out: &mut dyn Write,
    err: &mut dyn Write,
    code: &str,
    input: &str,
    replaced_by: &str,
    json: bool,
    message: &dyn std::fmt::Display,
) -> u8 {
    if json {
        let mut text = format!("{{\"error\":{},\"input\":{}", quote(code), quote(input));
        if !replaced_by.is_empty() {
            text.push_str(&format!(",\"replaced_by\":{}", quote(replaced_by)));
        }
        text.push_str("}\n");
        let _ = emit(out, &text);
    } else {
        let _ = writeln!(err, "countries: {message}");
    }
    NOT_FOUND
}

fn usage_error(err: &mut dyn Write, msg: &str) -> u8 {
    let _ = writeln!(err, "countries: {msg}\nRun `countries --help` for usage.");
    USAGE_ERROR
}

/// Writes `s` to `out`; 0 on success, 1 if writing fails.
fn emit(out: &mut dyn Write, s: &str) -> u8 {
    match out.write_all(s.as_bytes()).and_then(|()| out.flush()) {
        Ok(()) => 0,
        Err(_) => 1,
    }
}

/// Whether `s` is "-" followed by one or more ASCII digits, such as "-5".
fn is_number(s: &str) -> bool {
    s.len() > 1 && s.bytes().skip(1).all(|b| b.is_ascii_digit())
}

/// `s` as a JSON string literal.
fn quote(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\0'..='\u{1F}' => out.push_str(&format!("\\u{:04x}", c as u32)),
            _ => out.push(c),
        }
    }
    out.push('"');
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Runs the tool and returns its exit status, stdout and stderr.
    fn run_args(args: &[&str]) -> (u8, String, String) {
        let args: Vec<String> = args.iter().map(|a| a.to_string()).collect();
        let (mut out, mut err) = (Vec::new(), Vec::new());
        let status = run(&args, &mut out, &mut err);
        (
            status,
            String::from_utf8(out).unwrap(),
            String::from_utf8(err).unwrap(),
        )
    }

    #[test]
    fn resolve_prints_a_tab_separated_record() {
        let (status, out, _) = run_args(&["resolve", "United", "States"]);
        assert_eq!(status, 0);
        assert_eq!(out, "US\tUSA\t840\tUnited States\n");
    }

    #[test]
    fn resolve_json_prints_a_json_object() {
        let (status, out, _) = run_args(&["resolve", "USA", "--json"]);
        assert_eq!(status, 0);
        assert_eq!(
            out,
            "{\"alpha2\":\"US\",\"alpha3\":\"USA\",\"numeric\":\"840\",\"name\":\"United States\"}\n"
        );
    }

    #[test]
    fn info_lists_aliases_and_the_subdivision_count() {
        let (status, out, _) = run_args(&["info", "DE"]);
        assert_eq!(status, 0);
        assert!(out.contains("name:         Germany\n"));
        assert!(out.contains("Deutschland"));
        assert!(out.contains("subdivisions: 16\n"));
        let (_, out, _) = run_args(&["info", "US", "--json"]);
        assert_eq!(
            out,
            "{\"alpha2\":\"US\",\"alpha3\":\"USA\",\"numeric\":\"840\",\"name\":\"United States\",\
             \"aliases\":[\"America\",\"United States\",\"United States of America\",\"US\",\"U.S.A.\"],\
             \"subdivision_count\":51}\n"
        );
    }

    #[test]
    fn subdivisions_prints_one_line_per_subdivision() {
        let (status, out, _) = run_args(&["subdivisions", "US"]);
        assert_eq!(status, 0);
        assert_eq!(out.lines().count(), 51);
        assert!(out.starts_with("US-AK\tAlaska\n"));
        let (_, out, _) = run_args(&["subdivisions", "GB"]);
        assert!(out.contains("GB-KEN\tKent\tGB-ENG\n"));
        let (status, out, _) = run_args(&["subdivisions", "AQ", "--json"]);
        assert_eq!(status, 0);
        assert_eq!(
            out,
            "{\"country\":\"AQ\",\"count\":0,\"subdivisions\":[]}\n"
        );
    }

    #[test]
    fn subdivision_by_code_and_by_name() {
        let (status, out, _) = run_args(&["subdivision", "US-CA", "--json"]);
        assert_eq!(status, 0);
        assert_eq!(
            out,
            "{\"code\":\"US-CA\",\"name\":\"California\",\"country\":\"US\",\"parent\":\"\"}\n"
        );
        let (status, out, _) = run_args(&["subdivision", "Canada", "british", "columbia"]);
        assert_eq!(status, 0);
        assert!(out.starts_with("code:    CA-BC\n"));
        let (_, out, _) = run_args(&["subdivision", "GB-KEN"]);
        assert_eq!(
            out,
            "code:    GB-KEN\nname:    Kent\ncountry: GB\nparent:  GB-ENG\n"
        );
    }

    #[test]
    fn list_prints_all_countries() {
        let (status, out, _) = run_args(&["list"]);
        assert_eq!(status, 0);
        assert_eq!(out.lines().count(), 249);
        let (_, out, _) = run_args(&["list", "--json"]);
        assert!(out.starts_with("[{\"alpha2\":\"AD\","));
        assert!(out.ends_with("\"name\":\"Zimbabwe\"}]\n"));
    }

    #[test]
    fn unknown_input_exits_1_with_a_message() {
        let (status, out, err) = run_args(&["resolve", "Atlantis"]);
        assert_eq!(status, 1);
        assert_eq!(out, "");
        assert_eq!(err, "countries: unknown country: \"Atlantis\"\n");
        assert_eq!(run_args(&["subdivision", "US-ZZ"]).0, 1);
        assert_eq!(run_args(&["subdivisions", "Narnia"]).0, 1);
        let (status, _, err) = run_args(&["subdivision", "CN-11"]);
        assert_eq!(status, 1);
        assert_eq!(
            err,
            "countries: unknown subdivision: \"CN-11\" (retired; replaced by CN-BJ)\n"
        );
        let (status, _, err) = run_args(&["subdivision", "EE", "Tartu"]);
        assert_eq!(status, 1);
        assert_eq!(
            err,
            "countries: \"Tartu\" matches several subdivisions: EE-793 EE-796; use a code\n"
        );
    }

    #[test]
    fn unknown_input_with_json_prints_a_json_error() {
        let (status, out, err) = run_args(&["subdivision", "US-PR", "--json"]);
        assert_eq!(status, 1);
        assert_eq!(
            out,
            "{\"error\":\"unknown_subdivision\",\"input\":\"US-PR\",\"replaced_by\":\"PR\"}\n"
        );
        assert_eq!(err, "");
        let (status, out, _) = run_args(&["resolve", "Atlantis", "--json"]);
        assert_eq!(status, 1);
        assert_eq!(
            out,
            "{\"error\":\"unknown_country\",\"input\":\"Atlantis\"}\n"
        );
        let (status, out, _) = run_args(&["subdivision", "EE", "Tartu", "--json"]);
        assert_eq!(status, 1);
        assert_eq!(
            out,
            "{\"error\":\"ambiguous_subdivision\",\"input\":\"Tartu\",\"codes\":\"EE-793 EE-796\"}\n"
        );
    }

    #[test]
    fn bad_usage_exits_2() {
        for args in [
            &[][..],
            &["frobnicate"],
            &["resolve"],
            &["resolve", "  "],
            &["subdivisions"],
            &["subdivision"],
            &["list", "extra"],
            &["--nope"],
            &["--help", "--nope"],
        ] {
            let (status, out, err) = run_args(args);
            assert_eq!(status, 2, "{args:?}");
            assert_eq!(out, "", "{args:?}");
            assert!(
                err.ends_with("\nRun `countries --help` for usage.\n"),
                "{args:?}"
            );
        }
        assert_eq!(
            run_args(&["frobnicate"]).2,
            "countries: unknown command: frobnicate\nRun `countries --help` for usage.\n"
        );
        assert_eq!(
            run_args(&["-x"]).2,
            "countries: unknown option: -x\nRun `countries --help` for usage.\n"
        );
        // "-" followed by digits is an argument, not an option.
        assert_eq!(run_args(&["resolve", "-5"]).0, 1);
    }

    #[test]
    fn help_prints_usage_and_exits_0() {
        for args in [
            &["--help"][..],
            &["-h"],
            &["help"],
            &["resolve", "US", "-h"],
        ] {
            let (status, out, _) = run_args(args);
            assert_eq!(status, 0);
            assert_eq!(out, USAGE);
        }
        assert!(USAGE.contains("countries subdivision <code>"));
    }

    #[test]
    fn version_prints_the_version_and_data_version() {
        assert_eq!(run_args(&["--version"]).1, "countries 0.1.0 (CLDR 49.1)\n");
        assert_eq!(
            run_args(&["--version", "--json"]).1,
            "{\"version\":\"0.1.0\",\"data\":\"CLDR 49.1\"}\n"
        );
    }

    #[test]
    fn failed_stdout_write_exits_1() {
        struct Broken;
        impl Write for Broken {
            fn write(&mut self, _: &[u8]) -> io::Result<usize> {
                Err(io::ErrorKind::BrokenPipe.into())
            }
            fn flush(&mut self) -> io::Result<()> {
                Ok(())
            }
        }
        let args = vec!["list".to_string()];
        assert_eq!(run(&args, &mut Broken, &mut Vec::new()), 1);
    }

    #[test]
    fn quote_escapes_json_specials() {
        assert_eq!(quote("a\"b\\c\nd"), "\"a\\\"b\\\\c\\nd\"");
        assert_eq!(quote("\t"), "\"\\u0009\"");
        assert_eq!(quote("\u{1f}é"), "\"\\u001fé\"");
    }
}
