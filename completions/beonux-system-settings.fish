# SPDX-FileCopyrightText: 2026 Sebastien Rousseau and Beonux contributors
# SPDX-License-Identifier: MIT OR Apache-2.0
# The program names its pages itself, so a new one needs no change here.
complete -c beonux-system-settings -f
complete -c beonux-system-settings -n __fish_use_subcommand -a '(beonux-system-settings pages 2> /dev/null)' -d 'Open this page'
complete -c beonux-system-settings -n __fish_use_subcommand -a pages -d 'Print the name of each page'
complete -c beonux-system-settings -n __fish_use_subcommand -a catalogue -d 'Print every setting'
complete -c beonux-system-settings -n __fish_use_subcommand -a check -d 'Look for a setting without a control'
complete -c beonux-system-settings -n __fish_use_subcommand -a size -d 'Print the size of the window'
complete -c beonux-system-settings -n __fish_use_subcommand -a guard -d 'Put a display back'
complete -c beonux-system-settings -n __fish_use_subcommand -a desktop-stopped -d 'Offer help when the desktop does not start'
complete -c beonux-system-settings -l help -s h -d 'Show the help'
complete -c beonux-system-settings -l version -s V -d 'Show the version'
