#!/bin/sh
# SPDX-License-Identifier: MIT OR Apache-2.0
# Stands in for a program of the system: it writes down what it is asked, and what it is sent.
# A line "1 name words" in the file "fails" lets that call fail from the second time on.
at="${0%/*}/.."
name="${0##*/}"
call="$name"
[ $# = 0 ] || call="$name $*"
for last; do :; done
# What userdel and chown change, in the folder of the test and nowhere else.
[ "$name" = userdel ] && [ ! -e "$at/signed-in" ] && /usr/bin/sed -i "/^$last:/d" "$at/etc/passwd"
[ "$name" = chown ] && [ -e "$at/vanishes" ] && /usr/bin/mv "$last" "$at/away"
before=$(/usr/bin/grep -cxF "$call" "$at/asked")
echo "$call" >> "$at/asked"
/usr/bin/sed 's/^/  sent: /' >> "$at/asked"
while read -r times what; do
  if [ "$what" = "$call" ] && [ "$before" -ge "$times" ]; then
    echo "raw words" >&2
    exit 1
  fi
done < "$at/fails"
