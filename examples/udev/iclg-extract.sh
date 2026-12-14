#!/bin/sh
# Copyright (C) 2026 Intel Corporation
# SPDX-License-Identifier: MIT
#
# Extracts the Crash Log data from the PMT device given as argument, then
# rearms the device if it supports rearming, so that it can collect the next
# Crash Log.
#
# Usage: iclg-extract.sh <device>    (e.g. iclg-extract.sh crashlog0)
#
# Customization:
#   - Change ICLG or OUTPUT_PATH if iclg or the output directory is located
#     elsewhere.
#   - Rearming can be disabled by removing the rearm block at the end of this
#     script, for example to keep the first Crash Log in the device until it
#     is rearmed manually.
#   - Additional control commands can be added after the extraction.
#     Do not trigger a Crash Log collection on the same device from this
#     script, as its completion would start this script again in a loop.

set -eu

ICLG=/usr/local/bin/iclg
OUTPUT_PATH=/var/log/crashlog/

if [ $# -ne 1 ]; then
    echo "Usage: $0 <device>" >&2
    exit 1
fi

DEVICE="$1"

FILES=$("$ICLG" -vv extract -s "pmt:$DEVICE" "$OUTPUT_PATH")

if [ -z "$FILES" ]; then
    echo "No Crash Log extracted from $DEVICE" >&2
    exit 1
fi

echo "Extracted: $FILES"

# Rearm only the devices that support it, and don't fail the script if the
# rearm fails, as the Crash Log has already been extracted.
if [ -e "/sys/class/intel_pmt/$DEVICE/rearm" ]; then
    if "$ICLG" -vv rearm -s "pmt:$DEVICE"; then
        echo "Rearmed $DEVICE"
    else
        echo "Failed to rearm $DEVICE" >&2
    fi
fi
