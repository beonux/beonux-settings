.PHONY: check install

check:
	@python3 scripts/check-readme.py
	@bash -n usr/libexec/beonux-create-account
	@bash -n usr/libexec/beonux-first-login
	@bash -n etc/profile.d/90-beonux-rust-userland.sh
	@echo "[check] beonux-settings checks passed."

install:
	@mkdir -p "$(DESTDIR)/usr" "$(DESTDIR)/etc"
	@cp -a usr/. "$(DESTDIR)/usr/"
	@cp -a etc/. "$(DESTDIR)/etc/"
