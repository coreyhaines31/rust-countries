# rust-countries

Rust library and CLI for ISO 3166 countries and subdivisions: normalize names and codes, list states and provinces.

This is the Rust version of [blood-countries](https://github.com/coreyhaines31/blood-countries). There is also a Go version, [go-countries](https://github.com/coreyhaines31/go-countries).

`rust-countries` turns whatever a user typed ("USA", "United States", "us", "840", "Deutschland") into one ISO 3166-1 country, and lists or looks up the ISO 3166-2 subdivisions (states, provinces, regions) of a country. It is a library other Rust code imports, plus a small `countries` command. Everything runs offline from tables compiled into the binary: no network calls, accounts, or analytics.

## Build

You need Rust 1.85 or newer (the crate's `rust-version`).

```sh
cargo test
cargo build --release      # the CLI is target/release/countries
sh tools/smoke.sh          # smoke-test the release CLI
```

The crate is named `countries`. It has a library (`src/lib.rs`) and a binary named `countries` (`src/main.rs`).

### Dependencies

None. The library and CLI use only the Rust standard library, and `Cargo.lock` is committed.

## Library

Add the library to your package as a dependency, for example from Git:

```toml
[dependencies]
countries = { git = "https://github.com/coreyhaines31/rust-countries" }
```

Then call it:

```rust
let us = countries::resolve("United States of America")?; // Err(UnknownCountry)
assert!(us.alpha2 == "US" && us.alpha3 == "USA" && us.numeric == "840");
assert_eq!(us.name, "United States");

assert_eq!(countries::resolve(" uk ")?.alpha2, "GB");
assert!(countries::find("Atlantis").is_none()); // Option instead of an error

let ca = countries::subdivision("US-CA")?; // Err(UnknownSubdivision)
assert!(ca.name == "California" && ca.country == "US" && ca.parent.is_empty());

let qc = countries::find_subdivision("Canada", "Quebec")?; // by name, suffix "QC" or code "CA-QC"
assert_eq!(qc.code, "CA-QC");
assert_eq!(countries::subdivisions("CA")?.len(), 13);
# Ok::<(), Box<dyn std::error::Error>>(())
```

| Function | Returns |
|---|---|
| `resolve(input) -> Result<Country, UnknownCountry>` | the country for a code, name, or alias |
| `find(input) -> Option<Country>` | the same, as an `Option` |
| `list() -> &'static [Country]`, `count() -> usize` | all 249 countries, ordered by alpha-2 code |
| `aliases(alpha2) -> Vec<&'static str>` | the names `resolve` accepts for a country |
| `subdivisions(country) -> Result<&'static [Subdivision], UnknownCountry>` | a country's subdivisions, ordered by code |
| `subdivision(code) -> Result<Subdivision, UnknownSubdivision>` | one subdivision by ISO 3166-2 code |
| `find_subdivision(country, query) -> Result<Subdivision, FindSubdivisionError>` | one subdivision by name or code within a country |
| `normalize(text) -> String` | the matching key described below |
| `DATA_VERSION` | `"CLDR 49.1"` |

A `Country` has `alpha2`, `alpha3`, `numeric` (three digits with leading zeros) and `name` (the English short name). A `Subdivision` has `code` ("US-CA"), `country` ("US"), `name`, and `parent`, the code of the subdivision it sits inside ("GB-KEN" has parent "GB-ENG") or "" for a top-level one. Both are `Copy` structs of `&'static str` fields. Every error carries the trimmed `input` and implements `std::error::Error`. `UnknownSubdivision::replaced_by` names the replacement for a retired code (CN-11 is now CN-BJ, US-PR is now the country PR), and `AmbiguousSubdivision::codes` lists the matches when one country has two subdivisions with the same name. `FindSubdivisionError` is an enum of `UnknownCountry`, `UnknownSubdivision`, and `AmbiguousSubdivision`.

### How input is matched

`resolve` never guesses. It answers only for an exact code or an exact name after normalization, and fails otherwise ("Unitd States" and "United" both fail).

1. The input is normalized: surrounding whitespace is dropped and ASCII letters are lowercased. Latin letters with accents from U+00C0 to U+017F fold to ASCII ("Côte d’Ivoire" matches "cote divoire", "ß" matches "ss", "Ø" matches "o"). Periods and apostrophes, straight or curly, are removed ("U.S.A." is "usa"). "&" reads as "and", and other punctuation such as hyphens, commas, and parentheses separates words. Runs of spaces collapse, and a leading "the" is dropped ("The Bahamas" matches "Bahamas"). Other scripts, such as Greek or Cyrillic, are kept unchanged and are not case-folded.
2. One to three digits match the numeric code, so "4", "04" and "004" are Afghanistan.
3. Two or three letters match the alpha-2 or alpha-3 code.
4. Anything else, and codes that match nothing (such as "UK"), are looked up in the name table: the CLDR English name and its CLDR short and variant forms, "Saint" for every "St.", and a short list of extra names written for this project (such as "United States of America", "Great Britain", "Holland", and endonyms like "Deutschland", "España", "Österreich"). The extras are in `EXTRA_NAMES` in `tools/gen_data.py`.

Subdivision codes are matched case-insensitively after trimming. Subdivision names in `find_subdivision` are matched with the same normalization. Trimming removes ASCII whitespace (space, tab, line feed, form feed, carriage return) only.

## CLI

```sh
countries resolve "United States"      # US	USA	840	United States
countries resolve USA --json           # {"alpha2":"US","alpha3":"USA","numeric":"840","name":"United States"}
countries info DE                      # record, aliases, and subdivision count
countries subdivisions US              # US-AK	Alaska ... (51 lines)
countries subdivision US-CA            # code, name, country, parent
countries subdivision Canada Quebec    # by name within a country
countries list --json                  # all 249 countries as a JSON array
countries --help
```

Text output is tab-separated, one record per line; `--json` prints one JSON value. Multi-word names can be quoted or passed as separate words. The exit status is 0 when found, 1 when the input matches nothing (a message goes to stderr, or `{"error":"unknown_country","input":"..."}` to stdout with `--json`), and 2 for bad usage such as an unknown command or option.

## Data source and license

The tables in `countries/data/` are generated from **Unicode CLDR 49.1** (tag `release-49-1`, December 2026), which is distributed under the **Unicode License v3**, a permissive license that allows redistribution. `countries/data/DATA-LICENSE` keeps the license text and records which CLDR files are used. No ISO 3166 standard text is copied; the codes and English names come from CLDR.

- Countries: CLDR's regular two-letter regions with alpha-3 and numeric codes from `supplementalData.xml`, and English names from `main/en.xml`. CLDR regions that have no ISO 3166-1 assignment of their own are left out: Ascension (AC), Clipperton (CP), Sark (CQ), Diego Garcia (DG), Ceuta and Melilla (EA), Canary Islands (IC), Tristan da Cunha (TA), and Kosovo (XK, a user-assigned code). That leaves 249 countries.
- Subdivisions: the 5,027 regular codes in CLDR's `validity/subdivision.xml`, with English names from `subdivisions/en.xml` and parents from `supplemental/subdivisions.xml`. Retired codes and their replacements come from `supplementalMetadata.xml`.

The tables are tab-separated files with a header row: `countries.tsv`, `names.tsv` (normalized name keys), `fold.tsv` (the accent-folding table), `subdivisions.tsv`, and `subdivision_aliases.tsv` (retired codes). The crate embeds them with `include_str!`, and a test checks that the embedded copies match the files. They hold the same records as the blood-countries tables.

To regenerate the tables (maintainers only; builds and tests never use the network):

```sh
sh tools/fetch-cldr.sh /tmp/cldr
python3 -I tools/gen_data.py /tmp/cldr
```

The generator, the extra names, and the accent-folding table are part of this project and are MIT licensed.

## Coverage and limits of v1

- **Subdivision coverage:** 200 of the 249 countries have subdivisions, 5,027 in all, including the US (50 states plus DC), Canada (13), Australia (8), Germany (16), the United Kingdom (221: England, Scotland, Wales, Northern Ireland and the council areas under them), France (116), Italy (126), Spain (69), Mexico (32), India (36), Brazil (27), China (34), and Japan (47). The 49 with none are mostly small territories, such as Hong Kong, Puerto Rico, the Faroe Islands, Gibraltar, and Antarctica; CLDR lists US territories like Puerto Rico and Guam as countries of their own, not as US subdivisions.
- Subdivisions are returned for every level CLDR has, so a country with nested levels (the UK, France, Spain, Italy) mixes regions and the provinces or counties inside them. Use `parent` to tell them apart.
- Only English names, plus a few Latin-script endonyms. There are no official long names ("Federal Republic of Germany" is accepted as an alias but not returned as a field), no translations, and no fuzzy matching.
- Non-Latin input is compared as written, without case folding or Unicode normalization.
- Historic country codes (such as SU or YU) are not accepted.
- The data is a snapshot of CLDR 49.1 compiled into the binary; it changes only when the tables are regenerated.

## License

MIT, Copyright (c) 2026 Corey Haines; see `LICENSE`. The bundled CLDR data keeps its Unicode License v3; see `countries/data/DATA-LICENSE`.

## Other Rust base libraries

- [rust-currency](https://github.com/coreyhaines31/rust-currency): looks up ISO 4217 currencies and their minor units, and rounds and formats an amount for a locale
- [rust-language-tags](https://github.com/coreyhaines31/rust-language-tags): parses and canonicalizes BCP 47 language tags and reports the language and script
- [rust-units](https://github.com/coreyhaines31/rust-units): converts and formats length, mass, volume, temperature, and data sizes
- [rust-holidays](https://github.com/coreyhaines31/rust-holidays): checks public holidays and business days for a country and adds a number of business days
- [rust-recurrence](https://github.com/coreyhaines31/rust-recurrence): parses an iCalendar RRULE and lists the dates it produces
- [rust-file-types](https://github.com/coreyhaines31/rust-file-types): identifies a file from its leading bytes and extension and returns the MIME type
- [rust-slugs](https://github.com/coreyhaines31/rust-slugs): turns a title into a URL slug, including accents and non-Latin scripts
- [rust-cron](https://github.com/coreyhaines31/rust-cron): parses a cron expression and returns the next run times
- [rust-test-data](https://github.com/coreyhaines31/rust-test-data): generates fake names, emails, addresses, and dates from a seed
