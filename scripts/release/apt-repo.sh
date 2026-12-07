#!/usr/bin/env bash
# Builds the signed apt repository served from apt.nport.link (ADR-0086, ADR-0107).
#
#   apt-repo.sh <dir-with-new-debs> <out-dir> <gpg-key-id>
#
# <out-dir>/pool should already hold the bucket's pool (apt-repo.yml syncs it down first). The new
# .debs are added to it and **the whole pool is indexed**, not just this release's: the CLI (`nport`)
# and the desktop app (`nport-desktop`) release separately, and indexing one release alone dropped
# the other package from apt until its next release. apt offers the newest version of each.
#
# The key must already be in the gpg keyring with no passphrase.
set -euo pipefail

debs=$1 out=$2 key=$3
for deb in "$debs"/*.deb; do
  package=$(dpkg-deb -f "$deb" Package)
  version=$(dpkg-deb -f "$deb" Version)
  arch=$(dpkg-deb -f "$deb" Architecture)
  # Named from its own fields: `dpkg-scanpackages --arch` selects by file name (`*_amd64.deb`,
  # `*_all.deb`), so a .deb named anything else would be left out of the index without a word.
  mkdir -p "$out/pool/main/${package:0:1}/$package"
  cp "$deb" "$out/pool/main/${package:0:1}/$package/${package}_${version}_${arch}.deb"
done

cd "$out"
for arch in amd64 arm64; do
  dir="dists/stable/main/binary-$arch"
  mkdir -p "$dir"
  dpkg-scanpackages --arch "$arch" pool >"$dir/Packages" 2>/dev/null
  gzip -9fk "$dir/Packages"
done

apt-ftparchive \
  -o APT::FTPArchive::Release::Origin=NPort \
  -o APT::FTPArchive::Release::Label=NPort \
  -o APT::FTPArchive::Release::Suite=stable \
  -o APT::FTPArchive::Release::Codename=stable \
  -o APT::FTPArchive::Release::Architectures="amd64 arm64" \
  -o APT::FTPArchive::Release::Components=main \
  -o APT::FTPArchive::Release::Description="NPort" \
  release dists/stable >dists/stable/Release

gpg=(gpg --batch --yes --pinentry-mode loopback --local-user "$key")
"${gpg[@]}" --clearsign -o dists/stable/InRelease dists/stable/Release
"${gpg[@]}" --armor --detach-sign -o dists/stable/Release.gpg dists/stable/Release
# The binary keyring is what `signed-by=` expects; the armored copy is for people reading it.
gpg --batch --yes --export "$key" >nport.gpg
gpg --batch --yes --armor --export "$key" >nport.asc
