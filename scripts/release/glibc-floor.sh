#!/usr/bin/env bash
# Fails when a Linux binary needs a newer glibc than the oldest distribution NPort supports.
#
#   glibc-floor.sh <binary>
#
# 2.35 is Ubuntu 22.04's; Debian 12 has 2.36. The release builds run in an ubuntu:22.04 container
# (.github/actions/linux-build-container) so this holds on any runner; this is the check that it does.
set -euo pipefail

floor=2.35
needs=$(objdump -T "$1" | grep -o 'GLIBC_[0-9.]*' | sed 's/GLIBC_//' | sort -uV | tail -1)
if [ "$(printf '%s\n%s\n' "$needs" "$floor" | sort -V | tail -1)" != "$floor" ]; then
  echo "::error::$1 needs glibc $needs; the floor is $floor (Ubuntu 22.04). Build it in the ubuntu:22.04 container."
  exit 1
fi
echo "$1 needs glibc $needs, within the $floor floor"
