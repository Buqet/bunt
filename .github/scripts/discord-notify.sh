#!/usr/bin/env bash
# Отправка релиза в Discord: ссылка и установщик в канал релизов, список изменений в patch-notes.
# Нужны: TAG, GH_TOKEN, GITHUB_REPOSITORY и вебхуки DISCORD_WEBHOOK_RELEASES / DISCORD_WEBHOOK_PATCHNOTES.
# Если вебхук не задан, соответствующая отправка пропускается.
set -euo pipefail

VER="${TAG#v}"
INFO=$(gh release view "$TAG" --repo "$GITHUB_REPOSITORY" --json url,assets)
URL=$(jq -r '.url' <<<"$INFO")
EXE_NAME=$(jq -r '[.assets[].name | select(endswith("-setup.exe"))][0] // empty' <<<"$INFO")
EXE_URL=$(jq -r '[.assets[] | select(.name | endswith("-setup.exe")) | .url][0] // empty' <<<"$INFO")

awk -v v="$VER" '/^## /{p=($2==v); next} p' CHANGELOG.md | sed -e '/./,$!d' > notes.md
[ -s notes.md ] || echo "Изменения не описаны." > notes.md

# Упоминания из текста не должны никого пинговать
NOMENTION='{"parse":[]}'

if [ -n "${DISCORD_WEBHOOK_RELEASES:-}" ]; then
  DESC="Вышла новая версия Бунта.\n\n[Страница релиза]($URL)"
  [ -n "$EXE_URL" ] && DESC="$DESC\n[Скачать установщик]($EXE_URL)"
  PAYLOAD=$(jq -n --arg t "Бунт $TAG" --arg u "$URL" --arg d "$(printf '%b' "$DESC")" --argjson m "$NOMENTION" \
    '{allowed_mentions:$m, embeds:[{title:$t, url:$u, description:$d, color:3139493}]}')
  SENT=0
  if [ -n "$EXE_NAME" ]; then
    mkdir -p dl && gh release download "$TAG" --repo "$GITHUB_REPOSITORY" --pattern "$EXE_NAME" --dir dl
    SIZE=$(stat -c%s "dl/$EXE_NAME")
    # Лимит файла в вебхуке — 25 МБ; если больше, остаётся только ссылка
    if [ "$SIZE" -le 24000000 ]; then
      curl -fsS -X POST "$DISCORD_WEBHOOK_RELEASES" --form-string "payload_json=$PAYLOAD" -F "files[0]=@dl/$EXE_NAME" >/dev/null && SENT=1
    fi
  fi
  if [ "$SENT" = 0 ]; then
    curl -fsS -X POST "$DISCORD_WEBHOOK_RELEASES" -H 'Content-Type: application/json' -d "$PAYLOAD" >/dev/null
  fi
  echo "Релиз отправлен в канал релизов"
else
  echo "DISCORD_WEBHOOK_RELEASES не задан, пропускаю"
fi

if [ -n "${DISCORD_WEBHOOK_PATCHNOTES:-}" ]; then
  BODY=$(head -c 3800 notes.md)
  [ "$(wc -c < notes.md)" -gt 3800 ] && BODY="$BODY"$'\n…\n'"Полный список: $URL"
  PAYLOAD=$(jq -n --arg t "Бунт $VER: что нового" --arg u "$URL" --arg d "$BODY" --argjson m "$NOMENTION" \
    '{allowed_mentions:$m, embeds:[{title:$t, url:$u, description:$d, color:3139493}]}')
  curl -fsS -X POST "$DISCORD_WEBHOOK_PATCHNOTES" -H 'Content-Type: application/json' -d "$PAYLOAD" >/dev/null
  echo "Список изменений отправлен в patch-notes"
else
  echo "DISCORD_WEBHOOK_PATCHNOTES не задан, пропускаю"
fi
