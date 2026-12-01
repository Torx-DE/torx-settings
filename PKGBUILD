# Maintainer: Epiczhul <76625941+Epiczhul@users.noreply.github.com>
# Set this to the GitHub organisation or user that hosts the Torx repositories.
_gh_org=Torx-DE
pkgname=torx-settings-git
pkgver=0.1.0.r0.g0000000
pkgrel=1
pkgdesc='System settings for the Torx Desktop Environment'
arch=(x86_64 aarch64)
url="https://github.com/${_gh_org}/torx-settings"
license=(GPL3)
depends=(libxkbcommon wayland noto-fonts)
makedepends=(git cargo pkgconf)
provides=(torx-settings)
conflicts=(torx-settings)
source=("torx-settings::git+https://github.com/${_gh_org}/torx-settings.git"
        "torx-libs::git+https://github.com/${_gh_org}/torx-libs.git")
sha256sums=(SKIP SKIP)

pkgver() {
    cd "$srcdir/torx-settings"
    git describe --long --tags --abbrev=7 2>/dev/null | sed 's/^v//;s/\([^-]*-g\)/r\1/;s/-/./g' ||
        printf '0.1.0.r%s.g%s' "$(git rev-list --count HEAD)" "$(git rev-parse --short=7 HEAD)"
}

prepare() {
    cd "$srcdir/torx-settings"
    export RUSTUP_TOOLCHAIN=stable
    cargo fetch --target "$(rustc -vV | sed -n 's/host: //p')"
}

build() {
    cd "$srcdir/torx-settings"
    export RUSTUP_TOOLCHAIN=stable CARGO_TARGET_DIR=target
    cargo build --release --offline
}

package() {
    cd "$srcdir/torx-settings"
    install -Dm755 target/release/torx-settings -t "$pkgdir/usr/bin/"
    install -Dm644 data/torx-settings.desktop   -t "$pkgdir/usr/share/applications/"
    install -Dm644 LICENSE                      -t "$pkgdir/usr/share/licenses/$pkgname/"
}
