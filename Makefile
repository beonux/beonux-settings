.PHONY: check test install verify-install app app-check app-install test-page

export PYTHONDONTWRITEBYTECODE := 1
export PYTHONPYCACHEPREFIX := /tmp/beonux-settings-pycache
DESTDIR ?=

check:
	@python3 scripts/check-diagrams.py
	@python3 scripts/check-readme.py
	@python3 scripts/check-name.py
	@python3 scripts/check-settings.py
	@python3 scripts/check-deps.py
	@bash -n usr/libexec/beonux-first-login
	@bash -n etc/profile.d/90-beonux-rust-userland.sh
	@bash -n PKGBUILD
	@python3 -m py_compile scripts/check-readme.py scripts/check-settings.py
	@echo "[check] beonux-settings checks passed."

test: check
	@python3 -m unittest discover -s tests -v
	@$(MAKE) verify-install
	@echo "[test] beonux-settings tests passed."

install:
	@mkdir -p "$(DESTDIR)/usr" "$(DESTDIR)/etc"
	@cp -a usr/. "$(DESTDIR)/usr/"
	@cp -a etc/. "$(DESTDIR)/etc/"
	@chmod 0755 "$(DESTDIR)/usr/libexec/beonux-first-login"
	@chmod 0440 "$(DESTDIR)/etc/sudoers.d/10-wheel"

verify-install:
	@stage="$$(mktemp -d)" && trap 'rm -rf "$$stage"' EXIT && \
		$(MAKE) install DESTDIR="$$stage" >/dev/null && \
		test -x "$$stage/usr/libexec/beonux-first-login" && \
		test -f "$$stage/usr/lib/sysctl.d/70-beonux-performance.conf" && \
		test -f "$$stage/usr/lib/sysctl.d/99-beonux-hardening.conf" && \
		test -f "$$stage/usr/lib/udev/rules.d/60-beonux-ioschedulers.rules" && \
		test -f "$$stage/usr/lib/systemd/zram-generator.conf" && \
		test -f "$$stage/etc/ntpd-rs/ntp.toml" && \
		test "$$(python3 -c 'import os, stat, sys; print(format(stat.S_IMODE(os.stat(sys.argv[1]).st_mode), "o"))' "$$stage/etc/sudoers.d/10-wheel")" = "440" && \
		echo "[verify-install] Staged FHS install and permissions verified."

# System Settings needs Linux with the GTK 4 files for developers, version 4.16 or later to run.
app:
	@cargo build --release --locked

# The core has no dependencies, so it is checked on any computer with Rust.
core-check:
	@cargo fmt --all --check
	@cargo clippy --locked -p beonux-settings-core --all-targets -- -D warnings
	@cargo test --locked -p beonux-settings-core
.PHONY: core-check

app-check: core-check
	@cargo clippy --locked --workspace --all-targets -- -D warnings
	@cargo test --locked --workspace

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
