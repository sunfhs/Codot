#!/bin/bash
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
APP="$ROOT/build/Codot.app"
xattr -d com.apple.FinderInfo "$APP" 2>/dev/null || true
codesign --verify --deep --strict "$APP"
VERSION="$(plutil -extract CFBundleShortVersionString raw "$APP/Contents/Info.plist")"
ARCH="$(uname -m)"
[[ "$ARCH" != x86_64 ]] || ARCH=x64
NAME="Codot-v$VERSION-macos-$ARCH"
STAGE="$(mktemp -d "$ROOT/.build/package.XXXXXX")"
BUNDLE="$STAGE/$NAME"
mkdir -p "$BUNDLE/scripts"
ditto --norsrc --noextattr "$APP" "$BUNDLE/Codot.app"
cp "$ROOT/scripts/install.command" "$BUNDLE/scripts/install.command"
printf '#!/bin/bash\ncd "$(dirname "$0")"\nexec bash scripts/install.command\n' > "$BUNDLE/Install Codot.command"
chmod +x "$BUNDLE/Install Codot.command" "$BUNDLE/scripts/install.command"
cp "$ROOT/README.md" "$ROOT/Resources/NOTICE.md" "$ROOT/../LICENSE" "$BUNDLE/"
ditto -c -k --norsrc --noextattr --keepParent "$BUNDLE" "$STAGE/$NAME.zip"
mv "$STAGE/$NAME.zip" "$ROOT/build/"
(cd "$ROOT/build" && shasum -a 256 "$NAME.zip" > "$NAME.zip.sha256")
