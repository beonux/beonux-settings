#!/bin/sh
# SPDX-License-Identifier: MIT OR Apache-2.0
# A stand-in for tunnelward-guard in the tests. It answers from the files beside the link that starts it.
set -eu
cd "$(dirname "$0")"
echo "$*" >> words
case "$1" in
list)
    if [ -e profile ]; then
        printf '{"schema":"tunnelward-guard/list.v1","servers":[{"name":"files","running":1,"refusal":%s,"profile":%s}]}' "$(cat refusal 2> /dev/null || echo null)" "$(cat profile)"
    else
        cat list
    fi
    ;;
log) cat log ;;
look)
    echo "Words of the program itself." >&2
    if [ ! -e look ]; then
        echo "tunnelward-guard: The program does not answer." >&2
        exit 1
    fi
    cat look
    ;;
allow)
    if [ -e full ]; then
        echo "The disk is full." >&2
        exit 1
    fi
    cat > kept
    rm -f refusal
    [ ! -e profile ] || mv kept profile
    ;;
stop)
    if [ -e stuck ]; then
        echo "tunnelward-guard: It does not stop." >&2
        exit 1
    fi
    ;;
esac
