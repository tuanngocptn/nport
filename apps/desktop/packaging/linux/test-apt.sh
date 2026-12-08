#!/usr/bin/env bash
# The desktop .deb's repository handling, against a real signed repository, in the five orders people
# actually do things. Run as root on a throwaway Debian or Ubuntu (desktop-build.yml's linux-runs).
#
#   test-apt.sh <nport-desktop_*.deb>
#
# The package's postinst names https://apt.nport.link; a copy pointing at a local file:// repository
# is built from it, so the scripts under test are the shipped ones with only the URL changed.
set -euo pipefail
export DEBIAN_FRONTEND=noninteractive

deb=$(realpath "$1")
root=$(cd "$(dirname "$0")/../../../.." && pwd)
# dpkg-deb reads the control member itself, zstd included (Ubuntu's default), where piping it to tar
# fails silently without zstd installed and would skip every check below.
if ! dpkg-deb --info "$deb" postinst >/dev/null 2>&1; then
  echo "no postinst in $(basename "$deb") (a staging build adds no repository): nothing to test"
  exit 0
fi
apt-get -o Acquire::Retries=3 install -y -qq --no-install-recommends dpkg-dev apt-utils gnupg >/dev/null
# Start from a machine without NPort: an earlier step may have installed the real package, whose
# source points at apt.nport.link.
dpkg -r nport-desktop nport-desktop-staging >/dev/null 2>&1 || true
rm -f /etc/apt/sources.list.d/nport.list

work=$(mktemp -d) && cd "$work"
chmod 755 "$work" # apt reads a file:// repository as its unprivileged _apt user
repo=$work/repo
check() { if eval "$1"; then echo "ok: $2"; else echo "::error::FAILED: $2"; exit 1; fi; }
sources() { ls /etc/apt/sources.list.d/ | grep -c nport || true; }
# The output is read whole first: `! apt-get update | grep` under pipefail takes apt's own non-zero
# status, negates it, and passes exactly when apt failed.
apt_clean() {
  local said
  said=$(apt-get update 2>&1 || true)
  if grep -E '^(W|E):' <<<"$said"; then return 1; fi
}

# The shipped package, with the repository URL pointed at $repo and the shipped key swapped for a
# throwaway one that signs $repo.
gpg --batch --passphrase '' --quick-gen-key "test <t@t>" ed25519 sign never 2>/dev/null
key=$(gpg --list-secret-keys --with-colons | awk -F: '/^fpr/ { print $10; exit }')
dpkg-deb -R "$deb" pkg
sed -i "s#https://apt.nport.link#file://$repo#" pkg/DEBIAN/postinst
gpg --batch --armor --export "$key" >pkg/usr/share/keyrings/nport-archive-keyring.asc
dpkg-deb --root-owner-group -b pkg desktop.deb >/dev/null
package=$(dpkg-deb -f desktop.deb Package)

# The CLI's package beside it, as the repository will hold both.
mkdir -p cli/DEBIAN cli/usr/bin
printf '#!/bin/sh\necho nport cli\n' >cli/usr/bin/nport && chmod 755 cli/usr/bin/nport
printf 'Package: nport\nVersion: 3.0.0\nArchitecture: all\nMaintainer: t <t@t>\nDescription: t\n' >cli/DEBIAN/control
dpkg-deb --root-owner-group -b cli cli.deb >/dev/null
mkdir debs && cp desktop.deb cli.deb debs/
bash "$root/scripts/release/apt-repo.sh" debs "$repo" "$key" >/dev/null
check 'grep -q "^Package: nport$" $repo/dists/stable/main/binary-*/Packages && grep -q "^Package: $package$" $repo/dists/stable/main/binary-*/Packages' \
  "the repository lists both packages"
gpg --batch --armor --export "$key" >"$work/key.asc"
cli_line="deb [signed-by=$work/key.asc] file://$repo stable main"

echo "== 1. double-click install on a fresh machine"
apt-get install -y -qq ./desktop.deb >/dev/null 2>&1
check '[ "$(sources)" = 1 ]' "one nport source added"
check apt_clean "apt update is clean"
check 'apt-cache policy "$package" | grep -q "file:$repo"' "apt sees updates for $package from the repository"

echo "== 2. remove it"
dpkg -r "$package" >/dev/null
check '[ "$(sources)" = 0 ]' "its source goes with its key"
check apt_clean "apt update is clean"

echo "== 3. a CLI user installs the desktop app"
echo "$cli_line" >/etc/apt/sources.list.d/nport.list
apt-get install -y -qq ./desktop.deb >/dev/null 2>&1
check '[ "$(sources)" = 1 ] && grep -qF "$work/key.asc" /etc/apt/sources.list.d/nport.list' "the user's line is kept, no second one"
check apt_clean "apt update is clean (two signed-by values would break every source)"
dpkg -r "$package" >/dev/null
check 'grep -qF "$work/key.asc" /etc/apt/sources.list.d/nport.list' "removing the app keeps the user's own line"
rm /etc/apt/sources.list.d/nport.list

echo "== 4. the desktop app first, then the CLI install page"
apt-get install -y -qq ./desktop.deb >/dev/null 2>&1
echo "$cli_line" | tee /etc/apt/sources.list.d/nport.list >/dev/null
check '[ "$(sources)" = 1 ]' "the page's line replaced the package's"
check apt_clean "apt update is clean"
apt-get install -y -qq nport >/dev/null
check '[ "$(nport)" = "nport cli" ]' "the CLI installs from the same repository"
dpkg -r "$package" >/dev/null
check apt_clean "apt update is clean after removing the app"
rm /etc/apt/sources.list.d/nport.list

echo "== 5. an upgrade through apt keeps the source"
apt-get install -y -qq ./desktop.deb >/dev/null 2>&1
apt-get update -qq && apt-get install -y -qq --reinstall "$package" >/dev/null
check '[ "$(sources)" = 1 ]' "still one source after the upgrade"
echo "apt: all checks passed"
