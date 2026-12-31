# SPDX-FileCopyrightText: 2026 Sebastien Rousseau and Beonux contributors
# SPDX-License-Identifier: MIT OR Apache-2.0
# Cargo strips the programs, so there is nothing for a package of symbols.
%global debug_package %{nil}

Name:           beonux-settings
Version:        0.0.1
Release:        1%{?dist}
Summary:        System Settings for the Beonux desktop
License:        MIT OR Apache-2.0
URL:            https://github.com/beonux/beonux-settings
Source0:        %{url}/releases/download/v%{version}/%{name}-%{version}.tar.gz
Source1:        %{url}/releases/download/v%{version}/%{name}-%{version}-crates.tar.gz
ExclusiveArch:  x86_64 aarch64

BuildRequires:  cargo >= 1.92
BuildRequires:  gcc
BuildRequires:  make
BuildRequires:  pkgconfig(gtk4) >= 4.16
Requires:       polkit
Requires:       shadow-utils
Requires:       systemd

%description
One app in which a person changes how Beonux looks, sounds, connects and
behaves, in English and French. What concerns the whole computer goes through a
small helper that takes only named changes, after polkit has asked for an
administrator. Most pages need the window manager and the shell of Beonux.

%prep
%setup -q -b 1

%build
export CARGO_NET_OFFLINE=true RUSTFLAGS="--remap-path-prefix=$PWD=/usr/src/%{name}"
make build PREFIX=%{_prefix}

%check
make test-package

%install
make install PREFIX=%{_prefix} DESTDIR=%{buildroot}

%files
%license %{_datadir}/licenses/%{name}
%{_bindir}/beonux-system-settings
%{_prefix}/libexec/beonux-settings-helper
%{_prefix}/libexec/beonux-share-choice
%{_datadir}/applications/org.beonux.Settings.desktop
%{_datadir}/polkit-1/actions/org.beonux.settings.policy
%{_datadir}/bash-completion/completions/beonux-system-settings
%{_datadir}/fish/vendor_completions.d/beonux-system-settings.fish
%{_datadir}/zsh/site-functions/_beonux-system-settings
%{_mandir}/man1/beonux-system-settings.1*

%changelog
* Thu Dec 31 2026 Sebastien Rousseau <sebastienrousseau@users.noreply.github.com> - 0.0.1-1
- First version. It is not released yet.
