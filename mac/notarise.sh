#!/usr/bin/env bash
# SPDX-FileCopyrightText: 2026 Sebastien Rousseau and Beonux contributors
# SPDX-License-Identifier: MIT OR Apache-2.0
# notarise.sh OUT: let Apple look at OUT/Audio Player.app, and fasten the answer to it.
#
# NOTARY_KEY names the file with the key of App Store Connect, NOTARY_KEY_ID and NOTARY_ISSUER say which one it is.
# At the end macOS judges the app as it judges a download.
set -euo pipefail
app="$1/Audio Player.app"
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
codesign --verify --strict --deep "$app"
ditto -c -k --keepParent "$app" "$work/app.zip"
xcrun notarytool submit "$work/app.zip" --key "$NOTARY_KEY" --key-id "$NOTARY_KEY_ID" --issuer "$NOTARY_ISSUER" \
  --wait --timeout 30m
xcrun stapler staple "$app"
xcrun stapler validate "$app"
ditto "$app" "$work/Audio Player.app"
xattr -w com.apple.quarantine "0081;$(printf %x "$(date +%s)");Safari;" "$work/Audio Player.app"
spctl --assess --verbose=2 --type exec "$work/Audio Player.app"
