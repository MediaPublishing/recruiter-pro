#!/usr/bin/env bash
# Baut Recruiter Pro als Universal-App (Apple Silicon + Intel), signiert sie
# mit der Developer ID und packt sie in ein DMG.
#
#   packaging/macos.sh                                  # nur bauen und signieren
#   NOTARY_PROFILE=<Profil> packaging/macos.sh          # zusätzlich notarisieren + stapeln
#   NOTARY_PROFILE=<Profil> PUBLISH=1 packaging/macos.sh  # danach als GitHub-Release hochladen
#
# Das Notarisierungsprofil muss vorher einmal angelegt werden:
#   xcrun notarytool store-credentials <Profil> --apple-id <Apple-ID> --team-id <Team-ID>
set -euo pipefail
cd "$(dirname "$0")/.."

NAME="Recruiter Pro"
BIN="recruiter-pro"
BUNDLE_ID="ch.ainauten.recruiterpro"
VERSION="$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)"
IDENTITY="${SIGN_IDENTITY:-$(security find-identity -v -p codesigning | sed -n 's/.*"\(Developer ID Application:[^"]*\)".*/\1/p' | head -1)}"
[[ -n "$IDENTITY" ]] || { echo "Keine Developer-ID-Signatur gefunden." >&2; exit 1; }

OUT="dist"
APP="$OUT/$NAME.app"
DMG="$OUT/Recruiter-Pro-$VERSION-macOS.dmg"
WORK="$(mktemp -d)"
mkdir -p "$OUT"
[[ -e "$APP" ]] && mv "$APP" "$WORK/old.app"
[[ -e "$DMG" ]] && mv "$DMG" "$WORK/old.dmg"

# rustup-Toolchain bevorzugen (hat beide Targets), sonst das cargo im PATH
CARGO="$(rustup which cargo 2>/dev/null || command -v cargo)"
export PATH="$(dirname "$CARGO"):$PATH"
echo "Baue Version $VERSION für Apple Silicon und Intel …"
"$CARGO" build --release --target aarch64-apple-darwin
"$CARGO" build --release --target x86_64-apple-darwin

mkdir -p "$APP/Contents/MacOS" "$APP/Contents/Resources"
lipo -create -output "$APP/Contents/MacOS/$BIN" \
  "target/aarch64-apple-darwin/release/$BIN" "target/x86_64-apple-darwin/release/$BIN"

# App-Symbol
ICONSET="$WORK/AppIcon.iconset"
mkdir -p "$ICONSET"
for s in 16 32 128 256; do
  sips -z $s $s assets/icon.png --out "$ICONSET/icon_${s}x${s}.png" >/dev/null
  sips -z $((s*2)) $((s*2)) assets/icon.png --out "$ICONSET/icon_${s}x${s}@2x.png" >/dev/null
done
cp assets/icon.png "$ICONSET/icon_512x512.png"
iconutil -c icns "$ICONSET" -o "$APP/Contents/Resources/AppIcon.icns"

cat > "$APP/Contents/Info.plist" <<PLIST
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0"><dict>
  <key>CFBundleName</key><string>$NAME</string>
  <key>CFBundleDisplayName</key><string>$NAME</string>
  <key>CFBundleIdentifier</key><string>$BUNDLE_ID</string>
  <key>CFBundleExecutable</key><string>$BIN</string>
  <key>CFBundleIconFile</key><string>AppIcon</string>
  <key>CFBundlePackageType</key><string>APPL</string>
  <key>CFBundleShortVersionString</key><string>$VERSION</string>
  <key>CFBundleVersion</key><string>$VERSION</string>
  <key>LSMinimumSystemVersion</key><string>11.0</string>
  <key>NSHighResolutionCapable</key><true/>
  <key>LSApplicationCategoryType</key><string>public.app-category.business</string>
</dict></plist>
PLIST

echo "Signiere mit: $IDENTITY"
codesign --force --options runtime --timestamp --sign "$IDENTITY" "$APP"
codesign --verify --strict --verbose=2 "$APP"

echo "Erstelle DMG …"
STAGE="$WORK/dmg"
mkdir -p "$STAGE"
cp -R "$APP" "$STAGE/"
ln -s /Applications "$STAGE/Programme"
hdiutil create -volname "$NAME" -srcfolder "$STAGE" -ov -format UDZO "$DMG" >/dev/null
codesign --force --timestamp --sign "$IDENTITY" "$DMG"

if [[ -n "${NOTARY_PROFILE:-}" ]]; then
  echo "Notarisierung bei Apple (Profil $NOTARY_PROFILE) …"
  xcrun notarytool submit "$DMG" --keychain-profile "$NOTARY_PROFILE" --wait
  xcrun stapler staple "$DMG"
  xcrun stapler validate "$DMG"
  spctl --assess --type open --context context:primary-signature -vv "$DMG"
else
  echo "Hinweis: ohne NOTARY_PROFILE nicht notarisiert."
fi

if [[ "${PUBLISH:-}" == "1" ]]; then
  [[ -n "${NOTARY_PROFILE:-}" ]] || { echo "Veröffentlichen nur mit Notarisierung." >&2; exit 1; }
  TAG="v$VERSION"
  if gh release view "$TAG" >/dev/null 2>&1; then
    gh release upload "$TAG" "$DMG" --clobber
  else
    gh release create "$TAG" "$DMG" --title "Recruiter Pro $VERSION" \
      --notes "Notarisierte macOS-App (Apple Silicon und Intel). DMG öffnen und Recruiter Pro in den Ordner Programme ziehen."
  fi
fi

shasum -a 256 "$DMG"
echo "Fertig: $DMG"
