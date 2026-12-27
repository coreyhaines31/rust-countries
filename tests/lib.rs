use countries::{
    aliases, count, find, find_subdivision, list, normalize, resolve, subdivision, subdivisions,
    FindSubdivisionError, UnknownCountry,
};

fn alpha2_of(input: &str) -> &'static str {
    resolve(input).map_or("?", |c| c.alpha2)
}

fn is_unknown(input: &str) -> bool {
    resolve(input).is_err()
}

#[test]
fn united_states_spellings_and_codes_resolve_to_us() {
    for input in [
        "USA",
        "United States",
        "United States of America",
        "US",
        "us",
        "840",
        "U.S.A.",
    ] {
        assert_eq!(alpha2_of(input), "US", "{input}");
    }
}

#[test]
fn united_kingdom_spellings_and_codes_resolve_to_gb() {
    for input in ["UK", "GB", "GBR", "United Kingdom", "826"] {
        assert_eq!(alpha2_of(input), "GB", "{input}");
    }
}

#[test]
fn case_and_surrounding_whitespace_are_ignored() {
    assert_eq!(alpha2_of("  united STATES  "), "US");
    assert_eq!(alpha2_of("\tgbr\n"), "GB");
    assert_eq!(alpha2_of("uNiTeD   kInGdOm"), "GB");
}

#[test]
fn numeric_codes_accept_missing_leading_zeros() {
    assert_eq!(alpha2_of("4"), "AF");
    assert_eq!(alpha2_of("04"), "AF");
    assert_eq!(alpha2_of("004"), "AF");
    assert_eq!(alpha2_of("276"), "DE");
}

#[test]
fn accents_punctuation_and_endonyms() {
    assert_eq!(alpha2_of("Deutschland"), "DE");
    assert_eq!(alpha2_of("Côte d’Ivoire"), "CI");
    assert_eq!(alpha2_of("cote divoire"), "CI");
    assert_eq!(alpha2_of("Ivory Coast"), "CI");
    assert_eq!(alpha2_of("Bosnia & Herzegovina"), "BA");
    assert_eq!(alpha2_of("bosnia and herzegovina"), "BA");
    assert_eq!(alpha2_of("The Bahamas"), "BS");
    assert_eq!(alpha2_of("Saint Lucia"), "LC");
    assert_eq!(alpha2_of("St. Lucia"), "LC");
    assert_eq!(alpha2_of("Åland Islands"), "AX");
}

#[test]
fn unknown_input_fails_instead_of_guessing() {
    for input in [
        "Atlantis",
        "",
        "   ",
        "ZZ",
        "XK",
        "999",
        "1234",
        "United",
        "Unitd States",
    ] {
        assert!(is_unknown(input), "{input:?}");
    }
    assert!(find("Atlantis").is_none());
    assert!(find("Germany").is_some());
}

#[test]
fn unknown_country_error_keeps_the_trimmed_input() {
    let err = resolve("  Narnia ").unwrap_err();
    assert_eq!(
        err,
        UnknownCountry {
            input: "Narnia".into()
        }
    );
    assert_eq!(err.to_string(), "unknown country: \"Narnia\"");
    // Only ASCII whitespace is trimmed; a no-break space stays in the input.
    assert_eq!(resolve("\u{a0}Narnia").unwrap_err().input, "\u{a0}Narnia");
}

#[test]
fn country_record_has_every_code_and_the_cldr_name() {
    let de = resolve("DE").unwrap();
    assert_eq!(de.alpha3, "DEU");
    assert_eq!(de.numeric, "276");
    assert_eq!(de.name, "Germany");
    assert_eq!(resolve("AFG").unwrap().numeric, "004");
}

#[test]
fn list_has_all_249_iso_3166_1_countries_in_code_order() {
    let all = list();
    assert_eq!(all.len(), 249);
    assert_eq!(count(), 249);
    assert_eq!(all[0].alpha2, "AD");
    assert_eq!(all[248].alpha2, "ZW");
    assert!(all.windows(2).all(|w| w[0].alpha2 < w[1].alpha2));
}

#[test]
fn aliases_lists_the_names_resolve_accepts() {
    let names = aliases("GB");
    for name in ["UK", "Great Britain", "United Kingdom"] {
        assert!(names.contains(&name), "{name}");
    }
    assert_eq!(
        aliases("US"),
        [
            "America",
            "United States",
            "United States of America",
            "US",
            "U.S.A."
        ]
    );
    assert!(aliases("ZZ").is_empty());
}

#[test]
fn us_has_50_states_plus_dc() {
    let us = subdivisions("US").unwrap();
    assert_eq!(us.len(), 51);
    assert!(us
        .iter()
        .all(|s| s.country == "US" && s.code.starts_with("US-")));
    assert!(us.iter().any(|s| s.code == "US-DC"));
    assert_eq!(us[0].code, "US-AK");
}

#[test]
fn canada_has_13_provinces_and_territories() {
    let ca = subdivisions("Canada").unwrap();
    assert_eq!(ca.len(), 13);
    assert_eq!(ca[0].code, "CA-AB");
}

#[test]
fn subdivision_coverage_for_other_required_countries() {
    assert_eq!(subdivisions("AU").unwrap().len(), 8);
    assert_eq!(subdivisions("Germany").unwrap().len(), 16);
    assert!(subdivisions("UK").unwrap().len() > 200);
    assert_eq!(subdivisions("AQ").unwrap().len(), 0);
    // The first and last countries in the table border the search range.
    assert_eq!(subdivisions("AD").unwrap().len(), 7);
    assert_eq!(subdivisions("ZW").unwrap().last().unwrap().code, "ZW-MW");
}

#[test]
fn subdivisions_of_an_unknown_country_fails() {
    assert!(subdivisions("Atlantis").is_err());
}

#[test]
fn subdivision_lookup_by_code() {
    let ca = subdivision("US-CA").unwrap();
    assert_eq!(ca.name, "California");
    assert_eq!(ca.country, "US");
    assert_eq!(ca.parent, "");
    assert_eq!(subdivision(" us-ny ").unwrap().name, "New York");
    assert_eq!(subdivision("DE-BY").unwrap().name, "Bavaria");
    assert_eq!(subdivision("GB-ENG").unwrap().name, "England");
    assert_eq!(subdivision("GB-KEN").unwrap().parent, "GB-ENG");
}

#[test]
fn subdivision_lookup_rejects_bad_and_retired_codes() {
    let bad = subdivision("US-ZZ").unwrap_err();
    assert_eq!(bad.replaced_by, "");
    assert_eq!(bad.to_string(), "unknown subdivision: \"US-ZZ\"");
    let retired = subdivision("CN-11").unwrap_err();
    assert_eq!(retired.replaced_by, "CN-BJ");
    let to_country = subdivision(" us-pr ").unwrap_err();
    assert_eq!(to_country.input, "us-pr");
    assert_eq!(to_country.replaced_by, "PR");
    assert_eq!(
        to_country.to_string(),
        "unknown subdivision: \"us-pr\" (retired; replaced by PR)"
    );
    assert!(subdivision("California").is_err());
}

#[test]
fn find_subdivision_by_name_or_code_within_a_country() {
    let code = |country, query| find_subdivision(country, query).unwrap().code;
    assert_eq!(code("United States", "california"), "US-CA");
    assert_eq!(code("US", "CA"), "US-CA");
    assert_eq!(find_subdivision("us", "us-tx").unwrap().name, "Texas");
    assert_eq!(code("Canada", "Québec"), "CA-QC");
    assert_eq!(code("Canada", "quebec"), "CA-QC");
    assert_eq!(code("Deutschland", "Baden-Württemberg"), "DE-BW");
    assert!(matches!(
        find_subdivision("US", "Ontario"),
        Err(FindSubdivisionError::UnknownSubdivision(_))
    ));
    assert!(matches!(
        find_subdivision("US", ""),
        Err(FindSubdivisionError::UnknownSubdivision(e)) if e.input.is_empty()
    ));
    assert!(matches!(
        find_subdivision("Narnia", "x"),
        Err(FindSubdivisionError::UnknownCountry(e)) if e.input == "Narnia"
    ));
}

#[test]
fn find_subdivision_reports_names_shared_by_several_subdivisions() {
    match find_subdivision("Estonia", " viljandi ") {
        Err(FindSubdivisionError::AmbiguousSubdivision(e)) => {
            assert_eq!(e.input, "viljandi");
            assert_eq!(e.codes, "EE-84 EE-897 EE-899");
        }
        other => panic!("expected AmbiguousSubdivision, got {other:?}"),
    }
    // A code wins over names, even when the name is ambiguous.
    assert_eq!(find_subdivision("EE", "793").unwrap().name, "Tartu");
}

#[test]
fn normalize_folds_case_accents_and_punctuation() {
    assert_eq!(normalize("  Côte  d'Ivoire "), "cote divoire");
    assert_eq!(normalize("U.S.A."), "usa");
    assert_eq!(normalize("Straße"), "strasse");
    assert_eq!(normalize("Trinidad & Tobago"), "trinidad and tobago");
    assert_eq!(normalize("The Gambia"), "gambia");
    assert_eq!(normalize("Guinea-Bissau"), "guinea bissau");
    assert_eq!(normalize("Россия"), "Россия");
    // Edges of the fold table and the dash range, and "×" as a separator.
    assert_eq!(normalize("ÀſŒ"), "asoe");
    assert_eq!(normalize("a×b—c"), "a b c");
    assert_eq!(normalize("Ǎ"), "Ǎ");
    assert_eq!(normalize("the"), "the");
}

#[test]
fn every_country_resolves_by_each_of_its_codes_and_names() {
    for c in list() {
        assert_eq!(resolve(c.alpha2).unwrap(), *c);
        assert_eq!(resolve(&c.alpha3.to_lowercase()).unwrap(), *c);
        assert_eq!(resolve(c.numeric).unwrap(), *c);
        for name in aliases(c.alpha2) {
            assert_eq!(resolve(name).unwrap(), *c, "{name}");
        }
    }
}
