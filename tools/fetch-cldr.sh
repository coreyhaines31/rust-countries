#!/bin/sh
# Download the Unicode CLDR files tools/gen_data.py reads. Maintainers run this
# only to regenerate countries/data; builds and tests never touch the network.
# Usage: sh tools/fetch-cldr.sh DIR
set -eu
dir=${1:?usage: fetch-cldr.sh DIR}
tag=release-49-1
base="https://raw.githubusercontent.com/unicode-org/cldr/$tag"
mkdir -p "$dir"
for f in \
    common/main/en.xml \
    common/subdivisions/en.xml \
    common/supplemental/subdivisions.xml \
    common/supplemental/supplementalData.xml \
    common/supplemental/supplementalMetadata.xml \
    common/validity/region.xml \
    common/validity/subdivision.xml \
    LICENSE
do
    curl -fsSL "$base/$f" -o "$dir/$(echo "$f" | tr / _)"
done
echo "CLDR $tag files in $dir"
