#!/usr/bin/env python3
"""Generate the embedded data tables from Unicode CLDR XML files.

Usage: python3 -I tools/gen_data.py CLDR_DIR

CLDR_DIR holds the files tools/fetch-cldr.sh downloads. The script writes
countries/data/*.tsv, which the crate embeds with include_str!. It needs only
the Python standard library.
"""

import os
import sys
import unicodedata
import xml.etree.ElementTree as ET

CLDR_VERSION = "49.1"
CLDR_TAG = "release-49-1"

# CLDR regions that have no ISO 3166-1 assignment of their own: exceptionally
# reserved codes (AC, CP, CQ, DG, EA, IC, TA) and the user-assigned XK.
NOT_ISO = {"AC", "CP", "CQ", "DG", "EA", "IC", "TA", "XK"}

# Extra English names and a few Latin-script endonyms, written for this
# project (MIT). Every entry must not collide with another country's name.
EXTRA_NAMES = {
    "US": ["United States of America", "America", "U.S.A.", "U.S."],
    "GB": ["Great Britain", "Britain", "United Kingdom of Great Britain and Northern Ireland", "U.K."],
    "DE": ["Deutschland", "Federal Republic of Germany"],
    "AE": ["UAE", "Emirates"],
    "AT": ["Österreich"],
    "BE": ["België", "Belgique"],
    "BO": ["Plurinational State of Bolivia"],
    "BR": ["Brasil"],
    "BS": ["Bahamas, The"],
    "CH": ["Schweiz", "Suisse", "Svizzera"],
    "CN": ["People's Republic of China", "PRC"],
    "CZ": ["Česko"],
    "DK": ["Danmark"],
    "ES": ["España"],
    "FI": ["Suomi"],
    "FM": ["Micronesia", "Federated States of Micronesia"],
    "GM": ["Gambia, The"],
    "IE": ["Éire", "Republic of Ireland"],
    "IR": ["Islamic Republic of Iran"],
    "IT": ["Italia"],
    "KP": ["Democratic People's Republic of Korea", "DPRK"],
    "KR": ["Republic of Korea", "Korea, Republic of"],
    "LA": ["Lao People's Democratic Republic", "Lao PDR"],
    "MD": ["Republic of Moldova"],
    "MK": ["Macedonia", "Republic of North Macedonia"],
    "MM": ["Burma"],
    "MX": ["México"],
    "NL": ["Holland", "Nederland"],
    "NO": ["Norge"],
    "PL": ["Polska"],
    "RU": ["Russian Federation"],
    "SE": ["Sverige"],
    "SY": ["Syrian Arab Republic"],
    "TZ": ["United Republic of Tanzania"],
    "VA": ["Holy See", "Vatican", "Vatican City State"],
    "VE": ["Bolivarian Republic of Venezuela"],
    "VN": ["Viet Nam"],
}


def fold_table():
    """ASCII folds for U+00C0..U+017F (Latin-1 letters and Latin Extended-A)."""
    special = {
        "ß": "ss", "æ": "ae", "Æ": "ae", "ø": "o", "Ø": "o", "đ": "d", "Đ": "d",
        "ð": "d", "Ð": "d", "þ": "th", "Þ": "th", "ħ": "h", "Ħ": "h", "ı": "i",
        "ĳ": "ij", "Ĳ": "ij", "ł": "l", "Ł": "l", "œ": "oe", "Œ": "oe", "ŀ": "l",
        "Ŀ": "l", "ĸ": "k", "ŋ": "ng", "Ŋ": "ng", "ŉ": "n", "ſ": "s", "ŧ": "t", "Ŧ": "t", "×": " ", "÷": " ",
    }
    out = []
    for cp in range(0xC0, 0x180):
        ch = chr(cp)
        if ch in special:
            out.append(special[ch])
            continue
        base = "".join(c for c in unicodedata.normalize("NFKD", ch) if ord(c) < 128).lower()
        if not base.isalpha():
            raise SystemExit(f"no fold for U+{cp:04X}")
        out.append(base)
    return out


FOLD = fold_table()


def normalize(text):
    """Must match countries::normalize in src/normalize.rs."""
    out = []
    for ch in text:
        cp = ord(ch)
        if "A" <= ch <= "Z":
            out.append(ch.lower())
        elif "a" <= ch <= "z" or "0" <= ch <= "9":
            out.append(ch)
        elif ch == "&":
            out.append(" and ")
        elif ch in ".'" or cp in (0x2018, 0x2019, 0x02BC):
            pass
        elif cp < 0xC0 or 0x2010 <= cp <= 0x2015:
            out.append(" ")
        elif cp < 0x180:
            out.append(FOLD[cp - 0xC0])
        else:
            out.append(ch)
    words = "".join(out).split(" ")
    s = " ".join(w for w in words if w)
    if s.startswith("the "):
        s = s[4:]
    return s


def expand(text):
    out = []
    for tok in text.split():
        if "~" in tok:
            a, b = tok.split("~")
            for c in range(ord(a[-1]), ord(b) + 1):
                out.append(a[:-1] + chr(c))
        else:
            out.append(tok)
    return out


def validity(path):
    status = {}
    for e in ET.parse(path).getroot().iter("id"):
        for code in expand(e.text):
            status[code] = e.get("idStatus")
    return status


def iso_sub(cldr_code):
    """CLDR 'usca' -> ISO 3166-2 'US-CA'."""
    return cldr_code[:2].upper() + "-" + cldr_code[2:].upper()


def main():
    src = sys.argv[1]
    here = os.path.dirname(os.path.abspath(__file__))
    out_dir = os.path.join(here, "..", "countries", "data")
    p = lambda name: os.path.join(src, name)

    regions = validity(p("common_validity_region.xml"))
    codes = {e.get("type"): e.attrib for e in
             ET.parse(p("common_supplemental_supplementalData.xml")).getroot().iter("territoryCodes")}
    en = ET.parse(p("common_main_en.xml")).getroot()
    names = {}
    alt_names = {}
    for t in en.iter("territory"):
        if t.get("alt") is None:
            names[t.get("type")] = t.text
        else:
            alt_names.setdefault(t.get("type"), []).append(t.text)

    countries = []
    for code, st in sorted(regions.items()):
        if st != "regular" or len(code) != 2 or not code.isalpha() or code in NOT_ISO:
            continue
        m = codes[code]
        countries.append((code, m["alpha3"], m["numeric"].zfill(3), names[code]))
    alpha2 = {c[0] for c in countries}
    assert len(countries) == 249, len(countries)

    # Name keys: CLDR name and alt forms, "Saint" spellings of "St.", extras.
    keys = {}

    def add(text, code):
        key = normalize(text)
        if keys.get(key, (code,))[0] != code:
            raise SystemExit(f"name {text!r} maps to {keys[key][0]} and {code}")
        keys.setdefault(key, (code, text))

    for code, _, _, name in countries:
        for text in [name] + alt_names.get(code, []):
            add(text, code)
            if "St. " in text:
                add(text.replace("St. ", "Saint "), code)
    for code, extra in EXTRA_NAMES.items():
        assert code in alpha2, code
        for text in extra:
            add(text, code)

    subs_status = validity(p("common_validity_subdivision.xml"))
    sub_names = {e.get("type"): e.text for e in
                 ET.parse(p("common_subdivisions_en.xml")).getroot().iter("subdivision")}
    parent = {}
    for g in ET.parse(p("common_supplemental_subdivisions.xml")).getroot().iter("subgroup"):
        for c in g.get("contains").split():
            parent[c] = g.get("type")
    subs = []
    for code, st in subs_status.items():
        if st != "regular":
            continue
        assert code[:2].upper() in alpha2, code
        par = parent.get(code, "")
        par = iso_sub(par) if par and par.islower() else ""
        subs.append((iso_sub(code), code[:2].upper(), sub_names[code].strip(), par))
    subs.sort()
    sub_codes = {s[0] for s in subs}

    aliases = []
    meta = ET.parse(p("common_supplemental_supplementalMetadata.xml")).getroot()
    for e in meta.iter("subdivisionAlias"):
        repl = []
        for r in e.get("replacement").split():
            repl.append(r if len(r) == 2 else iso_sub(r))
        # Skip replacements this data cannot resolve, such as FR-CP -> CP
        # (Clipperton is a CLDR region without an ISO 3166-1 code).
        if not all(r in alpha2 or r in sub_codes for r in repl):
            print("skipping alias", e.get("type"), "->", " ".join(repl))
            continue
        aliases.append((iso_sub(e.get("type")), " ".join(repl)))
    aliases.sort()

    def write_tsv(name, columns, rows):
        with open(os.path.join(out_dir, name), "w", encoding="utf-8", newline="\n") as f:
            f.write("\t".join(columns) + "\n")
            for row in rows:
                for field in row:
                    assert "\t" not in field and "\n" not in field, (name, row)
                f.write("\t".join(row) + "\n")

    write_tsv("countries.tsv", ["alpha2", "alpha3", "numeric", "name"], countries)
    write_tsv("names.tsv", ["key", "alpha2", "text"],
              [(key, code, text) for key, (code, text) in sorted(keys.items())])
    write_tsv("fold.tsv", ["codepoint", "fold"],
              [("%04X" % (0xC0 + i), x) for i, x in enumerate(FOLD)])
    write_tsv("subdivisions.tsv", ["code", "country", "name", "parent"], subs)
    write_tsv("subdivision_aliases.tsv", ["code", "replacement"], aliases)

    per_country = {}
    for s in subs:
        per_country[s[1]] = per_country.get(s[1], 0) + 1
    print(f"countries={len(countries)} names={len(keys)} subdivisions={len(subs)} "
          f"countries_with_subdivisions={len(per_country)} aliases={len(aliases)}")


if __name__ == "__main__":
    main()
