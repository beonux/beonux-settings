.PHONY: check test install app app-check app-install test-page complexity

export PYTHONDONTWRITEBYTECODE := 1
export PYTHONPYCACHEPREFIX := /tmp/beonux-settings-pycache
DESTDIR ?=
PREFIX ?= /usr
HELPER = $(PREFIX)/libexec/beonux-settings-helper
SHARE = $(DESTDIR)$(PREFIX)/share
# The settings files of the image are in beonux-core. Two tests hold the pages and those files together.
export BEONUX_CORE ?= $(CURDIR)/../beonux-core

check:
	@python3 scripts/check-diagrams.py
	@python3 scripts/check-readme.py
	@python3 scripts/check-name.py
	@python3 scripts/check_names.py
	@python3 -I scripts/check_links.py
	@python3 -I scripts/check_versions.py
	@python3 scripts/check_unsafe.py
	@python3 scripts/check-deps.py
	@python3 -I scripts/check_inventory.py
	@bash -n scripts/hidden_screen.sh scripts/make-previews.sh scripts/release.sh scripts/try_package.sh
	@echo "[check] beonux-settings checks passed."

test: check
	@test -d "$(BEONUX_CORE)/mkosi.extra" || { \
		echo "make test needs the files of the image: git clone https://github.com/beonux/beonux-core $(BEONUX_CORE)" >&2; \
		echo "or name the folder of your copy: make test BEONUX_CORE=/the/folder" >&2; exit 1; }
	@python3 -m unittest discover -s tests -v
	@echo "[test] beonux-settings tests passed."

# System Settings needs Linux with the GTK 4 files for developers, version 4.16 or later to run.
app:
	@BEONUX_SETTINGS_HELPER="$(HELPER)" cargo build --release --locked

# Recipes for packages call it like this in every repository.
build: app

# What a package can test while it is built: no screen, no network and no other repository.
test-package:
	@cargo test --locked --offline -p beonux-settings-core -p beonux-settings-helper -p beonux-share-choice

# The core has no dependencies, so it is checked on any computer with Rust.
core-check:
	@cargo fmt --all --check
	@cargo fmt --manifest-path fuzz/Cargo.toml -- --check
	@cargo clippy --manifest-path fuzz/Cargo.toml --locked -- -D warnings
	@cargo clippy --locked -p beonux-settings-core --all-targets -- -D warnings
	@cargo test --locked -p beonux-settings-core
.PHONY: core-check

app-check: core-check
	@cargo clippy --locked --workspace --all-targets -- -D warnings
	@# One test follows the Tab key, on a screen that nobody sees.
	@GDK_BACKEND=x11 GSK_RENDERER=cairo GSETTINGS_BACKEND=memory GTK_A11Y=none xvfb-run -a cargo test --locked --workspace

# The same tests of the app in the way of Beonux, which has Wayland and no X11. Needs mutter.
app-wayland:
	@scripts/hidden_screen.sh cargo test --locked -p beonux-system-settings
	@# French words are longer, and every page has to hold them as well, also in a wide font where there is one.
	@FONTCONFIG_FILE=$(CURDIR)/tests/wide_font.conf LC_ALL=fr_FR.UTF-8 scripts/hidden_screen.sh cargo test --locked -p beonux-system-settings --bins tab_goes
.PHONY: app-wayland

# The app holds the place of its helper, so `make install` builds again when it was built for another prefix.
# After `make app` with the same prefix it builds nothing, and root needs no Rust.
install:
	@grep -qaF "$(HELPER)" target/release/beonux-system-settings 2>/dev/null || $(MAKE) --no-print-directory app
	@install -Dm0755 target/release/beonux-system-settings "$(DESTDIR)$(PREFIX)/bin/beonux-system-settings"
	@install -Dm0755 target/release/beonux-settings-helper "$(DESTDIR)$(HELPER)"
	@install -Dm0755 target/release/beonux-share-choice "$(DESTDIR)$(PREFIX)/libexec/beonux-share-choice"
	@install -Dm0644 usr/share/applications/org.beonux.Settings.desktop "$(SHARE)/applications/org.beonux.Settings.desktop"
	@install -Dm0644 usr/share/glib-2.0/schemas/org.beonux.appearance.gschema.xml "$(SHARE)/glib-2.0/schemas/org.beonux.appearance.gschema.xml"
	@# A package manager does this by itself, for the folder of the whole system.
	@[ -n "$(DESTDIR)" ] || glib-compile-schemas "$(SHARE)/glib-2.0/schemas"
	@install -Dm0644 usr/share/polkit-1/actions/org.beonux.settings.policy "$(SHARE)/polkit-1/actions/org.beonux.settings.policy"
	@sed -i 's|>/usr/libexec/beonux-settings-helper<|>$(HELPER)<|' "$(SHARE)/polkit-1/actions/org.beonux.settings.policy"
	@install -Dm0644 man/beonux-system-settings.1 "$(SHARE)/man/man1/beonux-system-settings.1"
	@install -Dm0644 completions/beonux-system-settings.bash "$(SHARE)/bash-completion/completions/beonux-system-settings"
	@install -Dm0644 completions/beonux-system-settings.fish "$(SHARE)/fish/vendor_completions.d/beonux-system-settings.fish"
	@install -Dm0644 completions/_beonux-system-settings "$(SHARE)/zsh/site-functions/_beonux-system-settings"
	@install -Dm0644 -t "$(SHARE)/licenses/beonux-settings" LICENSES/GPL-3.0-or-later.txt LICENSES/MIT.txt LICENSES/Apache-2.0.txt

# The image builds and installs in one step.
app-install: app install

# Takes away what `make install` has put there, and no file of anybody else.
uninstall:
	@rm -f "$(DESTDIR)$(PREFIX)/bin/beonux-system-settings" "$(DESTDIR)$(HELPER)" \
		"$(DESTDIR)$(PREFIX)/libexec/beonux-share-choice" \
		"$(SHARE)/applications/org.beonux.Settings.desktop" \
		"$(SHARE)/glib-2.0/schemas/org.beonux.appearance.gschema.xml" \
		"$(SHARE)/polkit-1/actions/org.beonux.settings.policy" \
		"$(SHARE)/bash-completion/completions/beonux-system-settings" \
		"$(SHARE)/fish/vendor_completions.d/beonux-system-settings.fish" \
		"$(SHARE)/zsh/site-functions/_beonux-system-settings" \
		"$(SHARE)/man/man1/beonux-system-settings.1" \
		"$(SHARE)/licenses/beonux-settings/GPL-3.0-or-later.txt" "$(SHARE)/licenses/beonux-settings/MIT.txt" "$(SHARE)/licenses/beonux-settings/Apache-2.0.txt"
	@[ -n "$(DESTDIR)" ] || [ ! -d "$(SHARE)/glib-2.0/schemas" ] || glib-compile-schemas "$(SHARE)/glib-2.0/schemas"
	@[ ! -d "$(SHARE)/licenses/beonux-settings" ] || rmdir --ignore-fail-on-non-empty "$(SHARE)/licenses/beonux-settings"

verify-install:
	@$(MAKE) --no-print-directory verify-prefix PREFIX=/usr/local
	@$(MAKE) --no-print-directory verify-prefix PREFIX=/usr

verify-prefix:
	@$(MAKE) --no-print-directory install DESTDIR="$(CURDIR)/target/stage"
	@python3 -I scripts/check_install.py target/stage $(PREFIX)
	@python3 -I scripts/check_manual.py man/beonux-system-settings.1 target/stage$(PREFIX)/bin/beonux-system-settings
	@python3 -I scripts/check_completions.py target/stage$(PREFIX)/bin/beonux-system-settings
	@python3 -I scripts/check_snippets.py "beonux-system-settings=target/stage$(PREFIX)/bin/beonux-system-settings --help" "beonux-system-settings=target/stage$(PREFIX)/bin/beonux-system-settings pages"
	@$(MAKE) --no-print-directory uninstall DESTDIR="$(CURDIR)/target/stage"
	@test -z "$$(find target/stage -type f)" || { echo "uninstall leaves files behind" >&2; exit 1; }

.PHONY: build test-package uninstall verify-install verify-prefix

# How long the core takes for what a person waits for. It fails above the limit in the program.
.PHONY: bench
bench:
	@cargo bench --locked -p beonux-settings-core

.PHONY: coverage
coverage:
	@python3 scripts/coverage.py
	@python3 scripts/coverage_rust.py beonux-settings-core beonux-settings-helper beonux-share-choice

# Random bytes for the files of the window manager, answers of other programs, and what the part that runs as root
# accepts. Needs cargo-fuzz and nightly Rust. `make core-check` replays what was found.
.PHONY: fuzz
fuzz:
	@for target in helper json kdl said texts; do \
		cargo +nightly fuzz run -a $$target -- -max_total_time=20 -max_len=1500 -timeout=5 || exit 1; \
	done

.PHONY: lean
lean:
	@PATH="$$HOME/.elan/bin:$$PATH" bash -c 'cd proofs && lake build'

# The list of parts of a release: every crate in it, with version, licence and checksum.
.PHONY: sbom
sbom:
	@python3 -I scripts/sbom.py

# The page behind the Test button. Look at it after a change: Chrome writes other bytes each time.
CHROME ?= google-chrome-stable
test-page:
	uv run --no-project --with fonttools==4.69.1 --with brotli==1.2.1 python scripts/draw_test_page.py \
		../beonux-fonts/fonts/web ../beonux-icons/brand/logo/beonux-symbol-black.svg src/app/src/test-page.pdf --chrome "$(CHROME)"

# It needs rust-code-analysis-cli 0.0.25.
complexity:
	@python3 -I scripts/complexity_check.py

# Every file names its licence.
.PHONY: licences
licences:
	@reuse lint --quiet
