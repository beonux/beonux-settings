#!/bin/sh
# SPDX-License-Identifier: MIT OR Apache-2.0
# Stands in for the launcher of the desktop: it keeps the rows, and chooses the one that the test wrote down.
at="${0%/*}/.."
/usr/bin/cat > "$at/shown"
/usr/bin/cat "$at/row"
