<!-- rexon-downloads-table -->
### Which file to download

| Your system | File | Install |
|---|---|---|
| Arch Linux, CachyOS and other Arch-based systems | `rexon-@VERSION@-@PKGREL@-x86_64.pkg.tar.zst` | `paru -S waywallen open-wallpaper-engine`, then `sudo pacman -U ./rexon-@VERSION@-@PKGREL@-x86_64.pkg.tar.zst` |
| Debian testing (forky) | `rexon_@VERSION@-1+forky_amd64.deb` | `sudo apt install ./rexon_@VERSION@-1+forky_amd64.deb` |
| Ubuntu 26.04 and its flavours | `rexon_@VERSION@-1+ubuntu26.04_amd64.deb` | `sudo apt install ./rexon_@VERSION@-1+ubuntu26.04_amd64.deb` |
| Fedora 45 | `rexon-@VERSION@-1.fc45.x86_64.rpm` | `sudo dnf install ./rexon-@VERSION@-1.fc45.x86_64.rpm` |
| openSUSE Tumbleweed | `rexon-@VERSION@-1.tw.x86_64.rpm` | `sudo zypper install --allow-unsigned-rpm ./rexon-@VERSION@-1.tw.x86_64.rpm` |
| Ubuntu 24.04, Linux Mint 22 and every other system | `Rexon-@VERSION@-x86_64.AppImage` | `chmod +x Rexon-@VERSION@-x86_64.AppImage && ./Rexon-@VERSION@-x86_64.AppImage` |
| Any system on ARM64 (aarch64) | `Rexon-@VERSION@-aarch64.AppImage` | `chmod +x Rexon-@VERSION@-aarch64.AppImage && ./Rexon-@VERSION@-aarch64.AppImage` |

A package fits only the release it is named after: each one is built against
that release's own Qt. Ubuntu 24.04 and Linux Mint 22 have Qt 6.4, older than
Rexon needs (6.8), so the AppImage, which carries its own Qt, is the file for
them. The deb and rpm packages carry the live wallpaper engine (waywallen and
Open Wallpaper Engine) inside; on Arch it comes from the AUR. Screen readers
work with the packages, not with the AppImage yet.

To check a download, put `SHA256SUMS` next to it and run
`sha256sum -c SHA256SUMS --ignore-missing`: every file you have must say `OK`.

The `.zsync` files are for AppImage update tools (AppImageUpdate, Gear Lever),
not for downloading.
`Rexon-@VERSION@-third-party-sources.tar` holds the complete source of every
LGPL/GPL part of the AppImages (one folder per architecture, each with its
`SOURCES-<arch>.txt`); the deb and rpm packages carry the source of their
bundled engine in `/usr/share/rexon/sources/`.
