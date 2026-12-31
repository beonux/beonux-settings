# SPDX-FileCopyrightText: 2026 Sebastien Rousseau and Beonux contributors
# SPDX-License-Identifier: MIT OR Apache-2.0
# The program names its pages itself, so a new one needs no change here.
_beonux_system_settings() {
    COMPREPLY=()
    [ "$COMP_CWORD" -eq 1 ] || return 0
    mapfile -t COMPREPLY < <(compgen -W "$(beonux-system-settings pages 2> /dev/null) pages catalogue check size guard desktop-stopped -h --help -V --version" -- "${COMP_WORDS[1]}")
}
complete -F _beonux_system_settings beonux-system-settings
