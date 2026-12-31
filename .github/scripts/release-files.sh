#!/usr/bin/env bash
# Validates that every expected M-Radr release asset is present and non-empty before publishing.
#
#   bash .github/scripts/release-files.sh <version> <dir>
set -euo pipefail

version=${1:?usage: release-files.sh <version> <dir>}
dir=${2:?usage: release-files.sh <version> <dir>}
deb=${version/-nightly./+nightly.}
required=(
  "-setup-$version.exe"
  "-setup-$version-macos-aarch64.dmg"
  "-setup-$version-macos-x86_64.dmg"
  "-$version-linux-x86_64.tar.gz"
  "_${deb}_amd64.deb"
)
optional=(
  "-$version-linux-x86_64.AppImage"
)
failed=0
for file in "${required[@]}" "${optional[@]}"; do
  if [ -s "$dir/m-radr$file" ]; then
    continue
  elif [ -e "$dir/m-radr$file" ]; then
    echo "::error::empty: m-radr$file" >&2
    failed=1
  elif [[ " ${optional[*]} " == *" $file "* ]]; then
    echo "::warning::missing, going ahead without it: m-radr$file"
  else
    echo "::error::missing: m-radr$file" >&2
    failed=1
  fi
done
exit $failed
