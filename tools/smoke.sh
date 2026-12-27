#!/bin/sh
# Smoke-test a built countries CLI: outputs and exit codes for the README examples.
# Usage: sh tools/smoke.sh [PATH_TO_COUNTRIES]   (default: target/release/countries)
set -eu
bin=${1:-target/release/countries}

fail() { echo "smoke: FAIL: $*" >&2; exit 1; }

test "$("$bin" resolve 'United States')" = "$(printf 'US\tUSA\t840\tUnited States')" || fail resolve
test "$("$bin" resolve USA --json)" = '{"alpha2":"US","alpha3":"USA","numeric":"840","name":"United States"}' || fail "resolve --json"
"$bin" info DE | grep -q 'name:         Germany' || fail info
"$bin" info DE | grep -q 'subdivisions: 16' || fail "info count"
test "$("$bin" subdivisions US | wc -l)" -eq 51 || fail "subdivisions US"
test "$("$bin" subdivisions CA | wc -l)" -eq 13 || fail "subdivisions CA"
"$bin" subdivision US-CA | grep -q California || fail "subdivision by code"
"$bin" subdivision Canada Quebec | grep -q 'code:    CA-QC' || fail "subdivision by name"
test "$("$bin" list | wc -l)" -eq 249 || fail list
"$bin" list --json | grep -q '^\[{"alpha2":"AD",' || fail "list --json"
"$bin" --help | grep -q Usage || fail help
test "$("$bin" --version)" = 'countries 0.1.0 (CLDR 49.1)' || fail version

# Exit status 1: no match, message on stderr or JSON error on stdout.
status=0; "$bin" resolve Atlantis >/dev/null 2>&1 || status=$?
test "$status" -eq 1 || fail "resolve Atlantis exit $status"
test "$("$bin" resolve Atlantis 2>&1 >/dev/null)" = 'countries: unknown country: "Atlantis"' || fail "resolve Atlantis message"
status=0; out=$("$bin" subdivision US-PR --json) || status=$?
test "$status" -eq 1 || fail "subdivision US-PR exit $status"
test "$out" = '{"error":"unknown_subdivision","input":"US-PR","replaced_by":"PR"}' || fail "subdivision US-PR --json"

# Exit status 2: bad usage.
for args in frobnicate --nope resolve "list extra" ""; do
    status=0
    # shellcheck disable=SC2086
    "$bin" $args >/dev/null 2>&1 || status=$?
    test "$status" -eq 2 || fail "'$args' exit $status"
done

echo "smoke: ok"
