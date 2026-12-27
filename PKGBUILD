# Maintainer: Sebastien Rousseau <contact@beonux.com>
pkgname=beonux-settings
pkgver=0.0.1
pkgrel=1
pkgdesc='System tuning, security defaults and Niri/Beonux Shell configuration for Beonux OS'
arch=('any')
url='https://github.com/beonux/beonux-settings'
license=('MIT')
depends=(
    'bash'
    'python'
    'systemd'
)
optdepends=(
    'beonux-ai: the offline assistant and Shift+Tab suggestions'
    'niri: scrollable-tiling Wayland compositor'
    'nftables: default-deny inbound firewall'
    'ntpd-rs: Network Time Security (NTS) clock synchronization'
    'plymouth: centered Beonux boot splash'
    'zram-generator: zstd compressed zram swap'
    'zsh: the default shell of the terminal'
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
