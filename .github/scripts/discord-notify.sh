#!/usr/bin/env bash
# Отправка релиза в Discord одним сообщением: установщик, список изменений и ссылки.
# Нужны: TAG, GH_TOKEN, GITHUB_REPOSITORY, DISCORD_WEBHOOK_RELEASES. Без вебхука отправка пропускается.
set -euo pipefail

if [ -z "${DISCORD_WEBHOOK_RELEASES:-}" ]; then
  echo "DISCORD_WEBHOOK_RELEASES не задан, пропускаю"
  exit 0
fi

SITE_URL="${SITE_URL:-https://bunt-app.github.io/}"
REPO_URL="https://github.com/$GITHUB_REPOSITORY"
RELEASES_URL="$REPO_URL/releases"

VER="${TAG#v}"
INFO=$(gh release view "$TAG" --repo "$GITHUB_REPOSITORY" --json url,assets)
URL=$(jq -r '.url' <<<"$INFO")
EXE_NAME=$(jq -r '[.assets[].name | select(endswith("-setup.exe"))][0] // empty' <<<"$INFO")
EXE_URL=$(jq -r '[.assets[] | select(.name | endswith("-setup.exe")) | .url][0] // empty' <<<"$INFO")

awk -v v="$VER" '/^## /{p=($2==v); next} p' CHANGELOG.md | sed -e '/./,$!d' > notes.md
[ -s notes.md ] || echo "Изменения не описаны." > notes.md

# Установщик прикладываем, если влезает в лимит вебхука (25 МБ)
ATTACH=""
if [ -n "$EXE_NAME" ]; then
  mkdir -p dl && gh release download "$TAG" --repo "$GITHUB_REPOSITORY" --pattern "$EXE_NAME" --dir dl
  if [ "$(stat -c%s "dl/$EXE_NAME")" -le 24000000 ]; then ATTACH="dl/$EXE_NAME"; fi
fi

LINKS="[Сайт]($SITE_URL) · [Релизы]($RELEASES_URL) · [Репозиторий]($REPO_URL)"
if [ -z "$ATTACH" ] && [ -n "$EXE_URL" ]; then LINKS="[Скачать установщик]($EXE_URL) · $LINKS"; fi

# Упоминания из текста не должны никого пинговать; срез по символам, а не байтам
PAYLOAD=$(jq -n --arg t "Бунт $TAG" --arg u "$URL" --rawfile n notes.md --arg l "$LINKS" \
  '{allowed_mentions:{parse:[]}, embeds:[{
    title:$t, url:$u, color:3139493,
    description: ("**Что нового**\n" + ($n | .[0:3500])
      + (if ($n | length) > 3500 then "\n…\nПолный список: " + $u else "" end)
      + "\n\n" + $l)
  }]}')

if [ -n "$ATTACH" ]; then
  curl -fsS -X POST "$DISCORD_WEBHOOK_RELEASES" --form-string "payload_json=$PAYLOAD" -F "files[0]=@$ATTACH" >/dev/null
else
  curl -fsS -X POST "$DISCORD_WEBHOOK_RELEASES" -H 'Content-Type: application/json' -d "$PAYLOAD" >/dev/null
fi
echo "Релиз отправлен в Discord"
