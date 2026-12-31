.PHONY: check test install app app-check app-install test-page complexity

export PYTHONDONTWRITEBYTECODE := 1
export PYTHONPYCACHEPREFIX := /tmp/beonux-settings-pycache
DESTDIR ?=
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
	@bash -n scripts/bench.sh scripts/make-previews.sh
	@python3 -m py_compile scripts/check-readme.py
	@echo "[check] beonux-settings checks passed."

test: check
	@python3 -m unittest discover -s tests -v
	@echo "[test] beonux-settings tests passed."

install: app-install

# System Settings needs Linux with the GTK 4 files for developers, version 4.16 or later to run.
app:
	@cargo build --release --locked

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

app-install: app
	@install -Dm0755 target/release/beonux-system-settings "$(DESTDIR)/usr/bin/beonux-system-settings"
	@install -Dm0755 target/release/beonux-settings-helper "$(DESTDIR)/usr/libexec/beonux-settings-helper"
	@install -Dm0755 target/release/beonux-share-choice "$(DESTDIR)/usr/libexec/beonux-share-choice"
	@install -Dm0644 usr/share/applications/org.beonux.Settings.desktop "$(DESTDIR)/usr/share/applications/org.beonux.Settings.desktop"
	@install -Dm0644 usr/share/polkit-1/actions/org.beonux.settings.policy "$(DESTDIR)/usr/share/polkit-1/actions/org.beonux.settings.policy"

.PHONY: bench
bench:
	@bash scripts/bench.sh

.PHONY: coverage
coverage:
	@python3 scripts/coverage.py
	@python3 scripts/coverage_rust.py beonux-settings-core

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

.PHONY: telemetry
telemetry:
	@python3 scripts/observability.py

.PHONY: sbom
sbom:
	@python3 scripts/sbom.py --verify

# The page behind the Test button. Look at it after a change: Chrome writes other bytes each time.
CHROME ?= google-chrome-stable
test-page:
	uv run --no-project --with fonttools==4.69.1 --with brotli==1.2.1 python scripts/draw_test_page.py \
		../beonux-fonts/fonts/web ../beonux-icons/brand/logo/beonux-symbol-black.svg src/app/src/test-page.pdf --chrome "$(CHROME)"

# It needs rust-code-analysis-cli 0.0.25.
complexity:
	@python3 -I scripts/complexity_check.py
