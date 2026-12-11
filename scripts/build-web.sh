#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
compiler=${SAOLA_COMPILER:-../saola-compiler/target/debug/rust-saoc}
theme=resources/saola/web/themes/default
mkdir -p resources/views/web/modules/auth resources/views/web/modules/todos platforms/web/generated/js/web/modules/auth platforms/web/generated/js/web/modules/todos public

for mod in auth todos; do
  view="$theme/views/modules/$mod/index.sao"
  ssr=$("$compiler" view-ssr "$view")
  client=$("$compiler" view-file "$view" --view-path="web.modules.$mod.index")
  printf '%s\n' "$ssr" > "resources/views/web/modules/$mod/index.html"
  printf '%s\n' "$client" > "platforms/web/generated/js/web/modules/$mod/index.ts"
done

cp "$theme/assets/css/app.css" public/app.css
npm exec --no -- vite build
