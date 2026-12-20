#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")/.."
# Compile the production removal routine with both destinations confined to a disposable directory.
ROOT=$(mktemp -d "$HOME/Library/Caches/Codot-test.XXXXXX")
trap 'rm -r "$ROOT"' EXIT
APP="$ROOT/Codot.app"
ID=com.sunfhs.Codot
AGENT="$ROOT/Library/LaunchAgents/$ID.plist"
mkdir -p "$ROOT/Library/LaunchAgents"
ditto --norsrc --noextattr build/Codot.app "$APP"
sed -e "s|/Applications/Codot.app|$APP|g" \
    -e "s|files.homeDirectoryForCurrentUser|URL(fileURLWithPath: \"$ROOT\")|" \
    Sources/Codot/Installation.swift > "$ROOT/Installation.swift"
grep -Fq "guard app.path == \"$APP\"" "$ROOT/Installation.swift"
grep -Fq "let agent = URL(fileURLWithPath: \"$ROOT\")" "$ROOT/Installation.swift"
sed '/^if CommandLine.arguments.contains("--diagnostics")/,$d' Sources/Codot/main.swift > "$ROOT/main.swift"
cat >> "$ROOT/main.swift" <<'SWIFT'
do { try Installation.uninstall() }
catch { exit(42) }
SWIFT
swiftc -module-cache-path .build/clang-module-cache -swift-version 6 "$ROOT/"*.swift Sources/Codot/{Services,Panel,ClaudeDesktop,Antigravity}.swift -o "$APP/Contents/MacOS/Codot"
codesign --force --sign - "$APP"
for other in CodexVisual CodexQuotaBar 'Codex Visual'; do
    mkdir "$ROOT/$other.app"
    echo preserve > "$ROOT/$other.app/marker"
done
echo unrelated > "$AGENT"
result=0
"$APP/Contents/MacOS/Codot" || result=$?
[[ $result == 42 && -d "$APP" && $(cat "$AGENT") == unrelated ]]
cp "Resources/$ID.plist" "$AGENT"
"$APP/Contents/MacOS/Codot"
[[ ! -e "$APP" && ! -e "$AGENT" ]]
for other in CodexVisual CodexQuotaBar 'Codex Visual'; do
    [[ $(cat "$ROOT/$other.app/marker") == preserve ]]
done
echo 'Codot isolated uninstall passed.'
