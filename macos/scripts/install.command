#!/bin/bash
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
SOURCE="$ROOT/Codot.app"
[[ -d "$SOURCE" ]] || SOURCE="$ROOT/build/Codot.app"
ID=com.sunfhs.Codot
APP=/Applications/Codot.app
AGENT="$HOME/Library/LaunchAgents/$ID.plist"
DOMAIN="gui/$(id -u)"
TEMPLATE="$SOURCE/Contents/Resources/$ID.plist"

refuse() {
  echo "Codot — Installation stopped / 安装已停止 / インストールを中止しました: $1" >&2
  exit 1
}
verify() {
  [[ -d "$1" && ! -L "$1" ]] &&
    [[ $(plutil -extract CFBundleIdentifier raw "$1/Contents/Info.plist") == "$ID" ]] &&
    [[ $(plutil -extract CFBundleExecutable raw "$1/Contents/Info.plist") == Codot ]] &&
    codesign --verify --deep --strict "$1"
}
[[ -d "$SOURCE" && ! -L "$SOURCE" ]] || refuse "$SOURCE"
[[ $(plutil -extract Label raw "$TEMPLATE") == "$ID" &&
   $(plutil -extract ProgramArguments.0 raw "$TEMPLATE") == "$APP/Contents/MacOS/Codot" ]] || refuse "$TEMPLATE"
mkdir -p "$HOME/Library/LaunchAgents"
[[ ! -L "$HOME/Library/LaunchAgents" && ! -L "$AGENT" && ! -L "$APP" ]] || refuse "$APP / $AGENT"
if [[ -e "$AGENT" ]]; then
  cmp -s "$AGENT" "$TEMPLATE" || refuse "$AGENT"
fi
if [[ -e "$APP" ]]; then
  verify "$APP" && cmp -s "$APP/Contents/Resources/$ID.plist" "$TEMPLATE" || refuse "$APP"
fi
loaded=false
if launchctl print "$DOMAIN/$ID" >/dev/null 2>&1; then
  launchctl print "$DOMAIN/$ID" | grep -F "program = $APP/Contents/MacOS/Codot" >/dev/null || refuse "$ID"
  if [[ ! -e "$AGENT" ]]; then
    [[ ! -e "$APP" ]] || refuse "$AGENT"
    launchctl bootout "$DOMAIN/$ID"
  else
    loaded=true
  fi
fi

STAGE="$(mktemp -d /Applications/.Codot.XXXXXX)"
ditto --norsrc --noextattr "$SOURCE" "$STAGE/Codot.app"
verify "$STAGE/Codot.app" || refuse "$STAGE"
if $loaded; then launchctl bootout "$DOMAIN" "$AGENT"; fi
if [[ -e "$APP" ]]; then
  BACKUP="$(mktemp -d "$HOME/.Trash/Codot.XXXXXX")"
  mv "$APP" "$BACKUP/"
fi
if ! mv "$STAGE/Codot.app" "$APP"; then
  if [[ -n "${BACKUP:-}" ]]; then mv "$BACKUP/Codot.app" "$APP"; fi
  if $loaded; then launchctl bootstrap "$DOMAIN" "$AGENT"; fi
  exit 1
fi
rmdir "$STAGE"
if [[ ! -e "$AGENT" ]]; then cp -n "$TEMPLATE" "$AGENT"; fi
cmp -s "$AGENT" "$TEMPLATE" || refuse "$AGENT"
launchctl bootstrap "$DOMAIN" "$AGENT"
echo 'Codot — Installed / 已安装 / インストール完了 — /Applications/Codot.app'
