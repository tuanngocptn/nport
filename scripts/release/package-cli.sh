#!/usr/bin/env bash
# Packages one built `nport` binary for release (ADR-0086).
#
#   package-cli.sh <rust-target> <version> <binary> <out-dir>
#
# Writes nport-<version>-<target>.tar.gz (.zip on Windows) and, for Linux, nport_<version>_<arch>.deb.
# The archives hold the binary at their root: the Homebrew formula and winget both install it by name.
set -euo pipefail

target=$1 version=$2 binary=$3 out=$4
root=$(cd "$(dirname "$0")/../.." && pwd)
mkdir -p "$out"
out=$(cd "$out" && pwd)
stage=$(mktemp -d)
trap 'rm -rf "$stage"' EXIT

name="nport-$version-$target"
case $target in
  *windows*)
    cp "$binary" "$stage/nport.exe"
    cp "$root/LICENSE" "$stage/LICENSE.txt"
    (cd "$stage" && 7z a -bd "$out/$name.zip" nport.exe LICENSE.txt >/dev/null)
    ;;
  *)
    cp "$binary" "$stage/nport"
    chmod 755 "$stage/nport"
    cp "$root/LICENSE" "$stage/LICENSE"
    tar -czf "$out/$name.tar.gz" -C "$stage" nport LICENSE
    ;;
esac

case $target in
  x86_64-unknown-linux-gnu) arch=amd64 ;;
  aarch64-unknown-linux-gnu) arch=arm64 ;;
  *) exit 0 ;;
esac

# Debian sorts `~` before anything, so 3.0.0~rc.1 < 3.0.0, which is what semver means by 3.0.0-rc.1.
# A plain `-` would read as a Debian revision instead.
deb_version=${version/-/\~}
# The newest glibc symbol the binary actually uses, so the dependency is what it needs, not a guess.
glibc=$(objdump -T "$binary" | grep -o 'GLIBC_[0-9.]*' | sed 's/GLIBC_//' | sort -V | tail -1)

pkg="$stage/deb"
install -Dm755 "$binary" "$pkg/usr/bin/nport"
install -Dm644 "$root/LICENSE" "$pkg/usr/share/doc/nport/copyright"
mkdir -p "$pkg/DEBIAN"
# The apt repository, so `apt upgrade` updates a .deb installed by hand; shared with the desktop
# app's package, which is why removing either one leaves it for the other (scripts/release/deb).
install -Dm644 "$root/scripts/release/deb/nport-archive-keyring.asc" "$pkg/usr/share/nport/nport-archive-keyring.asc"
install -m755 "$root/scripts/release/deb/postinst" "$root/scripts/release/deb/postrm" "$pkg/DEBIAN/"
cat >"$pkg/DEBIAN/control" <<CONTROL
Package: nport
Version: $deb_version
Architecture: $arch
Maintainer: Nick Pham <tuanngocptn@gmail.com>
Section: net
Priority: optional
Homepage: https://nport.link
Depends: libc6 (>= $glibc), libgcc-s1
Installed-Size: $(du -sk "$pkg/usr" | cut -f1)
Description: Expose localhost to a public *.nport.link URL
 Free, no account needed. Run "nport 3000" and get a public HTTPS URL.
CONTROL
dpkg-deb --root-owner-group --build "$pkg" "$out/nport_${deb_version}_$arch.deb" >/dev/null
