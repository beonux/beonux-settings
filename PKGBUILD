# Maintainer: Sebastien Rousseau <contact@beonux.com>
pkgname=beonux-settings
pkgver=0.0.1
pkgrel=1
pkgdesc='System tuning, security defaults, Niri/Beonux Shell configuration, and offline AI tooling for Beonux OS'
arch=('any')
url='https://github.com/beonux/beonux-settings'
license=('MIT')
depends=(
    'bash'
    'python'
    'systemd'
)
optdepends=(
    'llama.cpp: local offline AI inference server (beonux-ai.service)'
    'niri: scrollable-tiling Wayland compositor'
    'nftables: default-deny inbound firewall'
    'ntpd-rs: Network Time Security (NTS) clock synchronization'
    'plymouth: centered Beonux boot splash'
    'zram-generator: zstd compressed zram swap'
    'zsh: Shift+Tab offline terminal suggestions'
)
backup=(
    'etc/greetd/config.toml'
    'etc/nftables.conf'
    'etc/ntpd-rs/ntp.toml'
    'etc/plymouth/plymouthd.conf'
)

package() {
    cd "$startdir"
    make install DESTDIR="$pkgdir"
    install -Dm644 LICENSE "$pkgdir/usr/share/licenses/$pkgname/LICENSE"
}
