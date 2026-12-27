//! ISO 3166 countries and subdivisions: normalize names and codes, list
//! states and provinces.
//!
//! [`resolve`] turns whatever a user typed ("USA", "United States", "us",
//! "840", "Deutschland") into one ISO 3166-1 [`Country`], and
//! [`subdivisions`], [`subdivision`] and [`find_subdivision`] list or look up
//! its ISO 3166-2 [`Subdivision`]s. Everything runs offline from Unicode CLDR
//! 49.1 tables compiled into the crate.
//!
//! ```
//! let us = countries::resolve("United States of America").unwrap();
//! assert_eq!((us.alpha2, us.alpha3, us.numeric), ("US", "USA", "840"));
//! assert_eq!(us.name, "United States");
//!
//! let ca = countries::subdivision("US-CA").unwrap();
//! assert_eq!(ca.name, "California");
//! ```

use std::error::Error;
use std::fmt;

mod data;
mod normalize;

pub use normalize::normalize;

/// Compiles and runs the Rust examples in README.md.
#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct ReadmeDoctests;

use data::tables;

/// The CLDR release the tables come from.
pub const DATA_VERSION: &str = "CLDR 49.1";

/// One ISO 3166-1 country or territory.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Country {
    /// Two-letter code, such as "US".
    pub alpha2: &'static str,
    /// Three-letter code, such as "USA".
    pub alpha3: &'static str,
    /// Three-digit numeric code with leading zeros, such as "840" or "004".
    pub numeric: &'static str,
    /// English short name from CLDR, such as "United States".
    pub name: &'static str,
}

/// One ISO 3166-2 subdivision, such as a state, province, or region.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Subdivision {
    /// Full code, such as "US-CA".
    pub code: &'static str,
    /// The country's alpha-2 code, such as "US".
    pub country: &'static str,
    /// English name from CLDR, such as "California".
    pub name: &'static str,
    /// The code of the subdivision this one sits inside, or "" for a top-level one.
    pub parent: &'static str,
}

/// No country matches the input.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UnknownCountry {
    /// The input, with surrounding ASCII whitespace removed.
    pub input: String,
}

/// No subdivision matches the input.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UnknownSubdivision {
    /// The input, with surrounding ASCII whitespace removed.
    pub input: String,
    /// The codes that replaced a retired code, separated by spaces, or "".
    pub replaced_by: String,
}

/// More than one subdivision of the country has this name.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AmbiguousSubdivision {
    /// The input, with surrounding ASCII whitespace removed.
    pub input: String,
    /// The matching codes, separated by spaces.
    pub codes: String,
}

/// Why [`find_subdivision`] found no single subdivision.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FindSubdivisionError {
    UnknownCountry(UnknownCountry),
    UnknownSubdivision(UnknownSubdivision),
    AmbiguousSubdivision(AmbiguousSubdivision),
}

impl fmt::Display for UnknownCountry {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "unknown country: \"{}\"", self.input)
    }
}

impl fmt::Display for UnknownSubdivision {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "unknown subdivision: \"{}\"", self.input)?;
        if !self.replaced_by.is_empty() {
            write!(f, " (retired; replaced by {})", self.replaced_by)?;
        }
        Ok(())
    }
}

impl fmt::Display for AmbiguousSubdivision {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "\"{}\" matches several subdivisions: {}; use a code",
            self.input, self.codes
        )
    }
}

impl fmt::Display for FindSubdivisionError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnknownCountry(e) => e.fmt(f),
            Self::UnknownSubdivision(e) => e.fmt(f),
            Self::AmbiguousSubdivision(e) => e.fmt(f),
        }
    }
}

impl Error for UnknownCountry {}
impl Error for UnknownSubdivision {}
impl Error for AmbiguousSubdivision {}
impl Error for FindSubdivisionError {}

impl From<UnknownCountry> for FindSubdivisionError {
    fn from(e: UnknownCountry) -> Self {
        Self::UnknownCountry(e)
    }
}

impl From<UnknownSubdivision> for FindSubdivisionError {
    fn from(e: UnknownSubdivision) -> Self {
        Self::UnknownSubdivision(e)
    }
}

impl From<AmbiguousSubdivision> for FindSubdivisionError {
    fn from(e: AmbiguousSubdivision) -> Self {
        Self::AmbiguousSubdivision(e)
    }
}

/// The number of countries in the table.
pub fn count() -> usize {
    tables().countries.len()
}

/// Every country, ordered by alpha-2 code.
pub fn list() -> &'static [Country] {
    &tables().countries
}

/// Resolves an alpha-2, alpha-3 or numeric code, or an English name or alias,
/// to its country. See [`normalize`] for how names are matched.
pub fn resolve(input: &str) -> Result<Country, UnknownCountry> {
    find(input).ok_or_else(|| UnknownCountry {
        input: input.trim_ascii().to_string(),
    })
}

/// Like [`resolve`], but answers `None` instead of failing.
pub fn find(input: &str) -> Option<Country> {
    let t = tables();
    let key = normalize(input);
    if key.is_empty() {
        return None;
    }
    let by_code = if key.len() <= 3 && key.bytes().all(|b| b.is_ascii_digit()) {
        let numeric = format!("{key:0>3}");
        t.countries.iter().find(|c| c.numeric == numeric)
    } else if (key.len() == 2 || key.len() == 3) && key.bytes().all(|b| b.is_ascii_lowercase()) {
        let code = key.to_ascii_uppercase();
        t.countries
            .iter()
            .find(|c| c.alpha2 == code || c.alpha3 == code)
    } else {
        None
    };
    if let Some(c) = by_code {
        return Some(*c);
    }
    let i = t.names.binary_search_by(|n| n.key.cmp(key.as_str())).ok()?;
    by_alpha2(t.names[i].alpha2)
}

/// The English names and aliases [`resolve`] accepts for a country, given its
/// alpha-2 code, ordered by their normalized form.
pub fn aliases(alpha2: &str) -> Vec<&'static str> {
    tables()
        .names
        .iter()
        .filter(|n| n.alpha2 == alpha2)
        .map(|n| n.text)
        .collect()
}

/// The subdivisions of a country, ordered by code. `country` is anything
/// [`resolve`] accepts. A country without subdivisions in the data gives `[]`.
pub fn subdivisions(country: &str) -> Result<&'static [Subdivision], UnknownCountry> {
    let c = resolve(country)?;
    Ok(subdivisions_of(c.alpha2))
}

/// The subdivision with an ISO 3166-2 code such as "US-CA" (case and
/// surrounding ASCII whitespace are ignored). A retired code fails with the codes
/// that replaced it in [`UnknownSubdivision::replaced_by`].
pub fn subdivision(code: &str) -> Result<Subdivision, UnknownSubdivision> {
    let t = tables();
    let want = code.trim_ascii().to_ascii_uppercase();
    if let Ok(i) = t.subdivisions.binary_search_by(|s| s.code.cmp(&want)) {
        return Ok(t.subdivisions[i]);
    }
    let replaced_by = match t
        .subdivision_aliases
        .binary_search_by(|a| a.code.cmp(&want))
    {
        Ok(i) => t.subdivision_aliases[i].replacement.to_string(),
        Err(_) => String::new(),
    };
    Err(UnknownSubdivision {
        input: code.trim_ascii().to_string(),
        replaced_by,
    })
}

/// Finds a subdivision of `country` by its code suffix ("CA"), full code
/// ("US-CA") or English name ("California"). Names match like [`normalize`],
/// and a code match wins over a name match.
pub fn find_subdivision(country: &str, query: &str) -> Result<Subdivision, FindSubdivisionError> {
    let c = resolve(country)?;
    let subs = subdivisions_of(c.alpha2);
    let q = query.trim_ascii().to_ascii_uppercase();
    let prefix = format!("{}-", c.alpha2);
    let full = if q.starts_with(&prefix) {
        q
    } else {
        prefix + &q
    };
    if let Some(s) = subs.iter().find(|s| s.code == full) {
        return Ok(*s);
    }
    let key = normalize(query);
    let hits: Vec<&Subdivision> = if key.is_empty() {
        Vec::new()
    } else {
        subs.iter().filter(|s| normalize(s.name) == key).collect()
    };
    match hits.as_slice() {
        [one] => Ok(**one),
        [] => Err(UnknownSubdivision {
            input: query.trim_ascii().to_string(),
            replaced_by: String::new(),
        }
        .into()),
        many => Err(AmbiguousSubdivision {
            input: query.trim_ascii().to_string(),
            codes: many.iter().map(|s| s.code).collect::<Vec<_>>().join(" "),
        }
        .into()),
    }
}

fn by_alpha2(code: &str) -> Option<Country> {
    tables()
        .countries
        .iter()
        .find(|c| c.alpha2 == code)
        .copied()
}

fn subdivisions_of(alpha2: &str) -> &'static [Subdivision] {
    let all = &tables().subdivisions;
    let start = all.partition_point(|s| s.country < alpha2);
    let len = all[start..].partition_point(|s| s.country == alpha2);
    &all[start..start + len]
}
