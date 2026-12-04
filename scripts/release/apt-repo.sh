#!/usr/bin/env bash
# Builds the signed apt repository served from apt.nport.link (ADR-0086).
#
#   apt-repo.sh <dir-with-debs> <out-dir> <gpg-key-id>
#
# The key must already be in the gpg keyring with no passphrase.
# shortcut: the repository is rebuilt from this release's .debs alone, so `apt` only ever offers the
# latest version. Older .debs stay in the bucket's pool but are no longer listed; keep a history
# (aptly, or reading the old Packages back) if pinning an older version is ever needed.
set -euo pipefail

debs=$1 out=$2 key=$3
mkdir -p "$out/pool/main/n/nport"
cp "$debs"/*.deb "$out/pool/main/n/nport/"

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
  -o APT::FTPArchive::Release::Description="NPort CLI" \
  release dists/stable >dists/stable/Release

gpg=(gpg --batch --yes --pinentry-mode loopback --local-user "$key")
"${gpg[@]}" --clearsign -o dists/stable/InRelease dists/stable/Release
"${gpg[@]}" --armor --detach-sign -o dists/stable/Release.gpg dists/stable/Release
# The binary keyring is what `signed-by=` expects; the armored copy is for people reading it.
gpg --batch --yes --export "$key" >nport.gpg
gpg --batch --yes --armor --export "$key" >nport.asc
