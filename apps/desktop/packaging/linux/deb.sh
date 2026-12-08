#!/usr/bin/env bash
# Builds the desktop app's Debian package, which puts NPort in the app menu and updates it through apt.
#
#   deb.sh <linux-x86_64|linux-aarch64> <version> <binary> <out-dir> [staging]
#
# Installed under /usr, so the app sees it is package-managed and only says a newer version exists;
# apt installs it (crates/ui/src/update/install.rs). Production adds the apt repository on install
# (postinst); a staging build is never in that repository, so it gets no repository and its own names,
# and the two can be installed side by side.
set -euo pipefail

target=$1 version=$2 binary=$3 out=$4 staging=${5:-}
here=$(cd "$(dirname "$0")" && pwd)
root=$(cd "$here/../../../.." && pwd)

case $target in
  linux-x86_64) arch=amd64 ;;
  linux-aarch64) arch=arm64 ;;
  *) echo "unknown target $target" >&2; exit 1 ;;
esac

if [ -n "$staging" ]; then
  package=nport-desktop-staging name="NPort Staging" exe=nport-desktop-staging entry=link.nport.desktop.staging
else
  package=nport-desktop name=NPort exe=nport-desktop entry=link.nport.desktop
fi
# Debian sorts `~` before anything, so 3.0.0~rc.1 < 3.0.0, which is semver's 3.0.0-rc.1.
deb_version=${version/-/\~}
glibc=$(objdump -T "$binary" | grep -o 'GLIBC_[0-9.]*' | sed 's/GLIBC_//' | sort -V | tail -1)

pkg=$(mktemp -d)
trap 'rm -rf "$pkg"' EXIT
install -Dm755 "$binary" "$pkg/usr/bin/$exe"
install -Dm644 "$root/apps/desktop/icon.png" "$pkg/usr/share/icons/hicolor/512x512/apps/$exe.png"
install -Dm644 "$root/LICENSE" "$pkg/usr/share/doc/$package/copyright"
mkdir -p "$pkg/usr/share/applications"
# Named after the window's app id (crates/ui/src/lib.rs `with_app_id`): GNOME on Wayland matches a
# window to its launcher by that name, and X11 by StartupWMClass, so the dock shows one NPort icon.
cat >"$pkg/usr/share/applications/$entry.desktop" <<DESKTOP
[Desktop Entry]
Type=Application
Name=$name
GenericName=Localhost tunnel
Comment=Share localhost on a public URL
Exec=$exe
Icon=$exe
Terminal=false
Categories=Development;Network;
Keywords=tunnel;localhost;share;url;
StartupWMClass=link.nport.desktop
DESKTOP

mkdir -p "$pkg/DEBIAN"
if [ -z "$staging" ]; then
  # The apt repository, shared with the CLI's package: scripts/release/deb.
  install -Dm644 "$root/scripts/release/deb/nport-archive-keyring.asc" "$pkg/usr/share/$package/nport-archive-keyring.asc"
  install -m755 "$root/scripts/release/deb/postinst" "$root/scripts/release/deb/postrm" "$pkg/DEBIAN/"
fi
# The libraries the app loads with dlopen, which no linker records: X11 cursor and input, xkbcommon,
# and EGL for wgpu. EGL alone, not `libegl1 | libvulkan1`: the Vulkan loader is often present with no
# driver behind it (xvfb pulls it in on Ubuntu 26.04 and Debian 13), apt takes it as enough, and wgpu
# then finds no backend at all. libegl1 brings Mesa's EGL, which always renders, in software if need be.
# Found by starting it on a bare image until it stayed up; desktop-build.yml `linux-runs` installs this
# package on bare images to prove the list is still enough.
cat >"$pkg/DEBIAN/control" <<CONTROL
Package: $package
Version: $deb_version
Architecture: $arch
Maintainer: Nick Pham <tuanngocptn@gmail.com>
Section: net
Priority: optional
Homepage: https://nport.link
Depends: libc6 (>= $glibc), libgcc-s1, libx11-6, libxcursor1, libxi6, libxkbcommon0, libxkbcommon-x11-0, libegl1
Recommends: libwayland-client0, libgl1-mesa-dri
Installed-Size: $(du -sk "$pkg/usr" | cut -f1)
Description: Share localhost on a public *.nport.link URL
 The NPort desktop app. Free, no account: pick a port and get a public
 HTTPS URL, with every request shown as it arrives.
CONTROL
mkdir -p "$out"
dpkg-deb --root-owner-group --build "$pkg" "$out/${package}_${deb_version}_$arch.deb" >/dev/null
echo "$out/${package}_${deb_version}_$arch.deb"
