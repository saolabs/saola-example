#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
compiler=${SAOLA_COMPILER:-../saola-compiler/target/debug/rust-saoc}
theme=resources/saola/web/themes/default
view="$theme/views/todo.sao"
mkdir -p resources/views/web public
ssr=$("$compiler" view-ssr "$view")
client=$("$compiler" view-file "$view" --view-path=web.todo)
printf '%s\n' "$ssr" > resources/views/web/todo.html
printf '%s\n' "$client" > "$theme/views/todo.generated.ts"
cp "$theme/todo.css" public/todo.css
npm exec --no -- vite build
