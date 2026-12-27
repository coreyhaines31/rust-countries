//! The CLDR tables in `countries/data/`, embedded at compile time and parsed
//! once on first use.

use std::sync::OnceLock;

use crate::{Country, Subdivision};

pub(crate) const COUNTRIES_TSV: &str = include_str!("../countries/data/countries.tsv");
pub(crate) const NAMES_TSV: &str = include_str!("../countries/data/names.tsv");
pub(crate) const FOLD_TSV: &str = include_str!("../countries/data/fold.tsv");
pub(crate) const SUBDIVISIONS_TSV: &str = include_str!("../countries/data/subdivisions.tsv");
pub(crate) const SUBDIVISION_ALIASES_TSV: &str =
    include_str!("../countries/data/subdivision_aliases.tsv");

/// A normalized name and the country it names.
pub(crate) struct NameKey {
    pub key: &'static str,
    pub alpha2: &'static str,
    pub text: &'static str,
}

/// A retired subdivision code and the codes that replaced it, separated by spaces.
pub(crate) struct SubdivisionAlias {
    pub code: &'static str,
    pub replacement: &'static str,
}

pub(crate) struct Tables {
    pub countries: Vec<Country>,
    /// Sorted by key.
    pub names: Vec<NameKey>,
    /// ASCII folds for U+00C0 to U+017F, indexed by code point minus 0xC0.
    pub fold: Vec<&'static str>,
    /// Sorted by code, so each country's subdivisions are contiguous.
    pub subdivisions: Vec<Subdivision>,
    /// Sorted by code.
    pub subdivision_aliases: Vec<SubdivisionAlias>,
}

pub(crate) fn tables() -> &'static Tables {
    static TABLES: OnceLock<Tables> = OnceLock::new();
    TABLES.get_or_init(|| Tables {
        countries: rows::<4>(COUNTRIES_TSV)
            .map(|[alpha2, alpha3, numeric, name]| Country {
                alpha2,
                alpha3,
                numeric,
                name,
            })
            .collect(),
        names: rows::<3>(NAMES_TSV)
            .map(|[key, alpha2, text]| NameKey { key, alpha2, text })
            .collect(),
        fold: rows::<2>(FOLD_TSV).map(|[_, fold]| fold).collect(),
        subdivisions: rows::<4>(SUBDIVISIONS_TSV)
            .map(|[code, country, name, parent]| Subdivision {
                code,
                country,
                name,
                parent,
            })
            .collect(),
        subdivision_aliases: rows::<2>(SUBDIVISION_ALIASES_TSV)
            .map(|[code, replacement]| SubdivisionAlias { code, replacement })
            .collect(),
    })
}

/// The rows of a TSV table after its header line, each split into `N` fields.
/// The tables are part of the crate, so a malformed row is a build defect.
pub(crate) fn rows<const N: usize>(tsv: &'static str) -> impl Iterator<Item = [&'static str; N]> {
    tsv.lines().skip(1).map(|line| {
        let mut fields = line.split('\t');
        let row = std::array::from_fn(|_| fields.next().expect("data row has too few fields"));
        assert!(fields.next().is_none(), "data row has too many fields");
        row
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The tables compiled into the crate are the files in `countries/data/`,
    /// and parsing them loses nothing.
    #[test]
    fn embedded_tables_match_the_data_files() {
        let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/countries/data/");
        for (file, embedded, columns) in [
            (
                "countries.tsv",
                COUNTRIES_TSV,
                "alpha2\talpha3\tnumeric\tname",
            ),
            ("names.tsv", NAMES_TSV, "key\talpha2\ttext"),
            ("fold.tsv", FOLD_TSV, "codepoint\tfold"),
            (
                "subdivisions.tsv",
                SUBDIVISIONS_TSV,
                "code\tcountry\tname\tparent",
            ),
            (
                "subdivision_aliases.tsv",
                SUBDIVISION_ALIASES_TSV,
                "code\treplacement",
            ),
        ] {
            let on_disk = std::fs::read_to_string(format!("{dir}{file}")).unwrap();
            assert_eq!(embedded, on_disk, "{file}");
            assert_eq!(embedded.lines().next(), Some(columns), "{file}");
            assert!(
                embedded.ends_with('\n') && !embedded.contains('\r'),
                "{file}"
            );
        }

        let t = tables();
        let lines = |tsv: &str| tsv.lines().skip(1).map(String::from).collect::<Vec<_>>();
        let rebuilt: Vec<String> = t
            .countries
            .iter()
            .map(|c| [c.alpha2, c.alpha3, c.numeric, c.name].join("\t"))
            .collect();
        assert_eq!(lines(COUNTRIES_TSV), rebuilt);
        let rebuilt: Vec<String> = t
            .subdivisions
            .iter()
            .map(|s| [s.code, s.country, s.name, s.parent].join("\t"))
            .collect();
        assert_eq!(lines(SUBDIVISIONS_TSV), rebuilt);

        assert_eq!(t.countries.len(), 249);
        assert_eq!(t.names.len(), 335);
        assert_eq!(t.subdivisions.len(), 5027);
        assert_eq!(t.subdivision_aliases.len(), 136);
        assert_eq!(t.fold.len(), 0x180 - 0xC0);
        for (i, [codepoint, _]) in rows::<2>(FOLD_TSV).enumerate() {
            assert_eq!(codepoint, format!("{:04X}", 0xC0 + i));
        }
    }

    /// Lookups binary-search these tables and take each country's
    /// subdivisions as one contiguous run.
    #[test]
    fn tables_are_sorted_with_unique_keys() {
        let t = tables();
        assert!(t.countries.windows(2).all(|w| w[0].alpha2 < w[1].alpha2));
        assert!(t.names.windows(2).all(|w| w[0].key < w[1].key));
        assert!(t.subdivisions.windows(2).all(|w| w[0].code < w[1].code));
        assert!(t
            .subdivisions
            .windows(2)
            .all(|w| w[0].country <= w[1].country));
        assert!(t
            .subdivision_aliases
            .windows(2)
            .all(|w| w[0].code < w[1].code));
        for n in &t.names {
            assert_eq!(crate::normalize(n.text), n.key, "{}", n.text);
            assert!(t.countries.iter().any(|c| c.alpha2 == n.alpha2));
        }
        for s in &t.subdivisions {
            assert_eq!(s.code.split_once('-').unwrap().0, s.country);
        }
    }
}
