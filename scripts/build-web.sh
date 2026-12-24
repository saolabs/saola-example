#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
compiler=${SAOLA_COMPILER:-../.cargo-target/debug/rust-saoc}
theme=resources/saola/web/themes/default
gen=platforms/web/generated/js
mkdir -p public

# Thư viện component (`@use saolaui::…`): tìm qua cargo metadata, ghi storage/saola/ui-libraries.json cho rust-saoc.
export SAOLA_UI_LIBS="$PWD/storage/saola/ui-libraries.json"
node -e "require('./node_modules/@saolabs/builder/src/context-packages.js').uiLibraries(process.cwd())"

compile() { # <tệp .sao> <tên view> <tệp html> <tệp ts>
  mkdir -p "$(dirname "$3")" "$(dirname "$4")"
  "$compiler" view-ssr "$1" > "$3"
  "$compiler" view-file "$1" --view-path="$2" > "$4"
}

for mod in auth todos ui lamson books; do
  compile "$theme/views/modules/$mod/index.sao" "web.modules.$mod.index" \
    "resources/views/web/modules/$mod/index.html" "$gen/web/modules/$mod/index.ts"
done

# View `.sao` của mỗi thư viện, dùng tại chỗ trong crate: biên dịch thành `<tiền tố>.<nhóm>.<tên>` và gom vào một registry.
registry="$gen/ui-libraries.ts"
imports=$(mktemp); entries=$(mktemp)
node -e "for (const [n, l] of Object.entries(require(process.argv[1]))) console.log(n + ' ' + l.root)" "$SAOLA_UI_LIBS" |
while read -r name root; do
  rm -rf "resources/views/$name" "$gen/$name" "public/$name"
  (cd "$root/sao" && find . -name '*.sao' ! -name '*.native.sao') | sed 's|^\./||; s|\.sao$||' | sort |
  while read -r rel; do
    view="$name.${rel//\//.}"
    compile "$root/sao/$rel.sao" "$view" "resources/views/$name/$rel.html" "$gen/$name/$rel.ts"
    ident=$(echo "$view" | tr '.-' '__')
    echo "import $ident from './$name/$rel';" >> "$imports"
    echo "  '$view': $ident," >> "$entries"
  done
  # CSS (token, font, lớp sui-*) và font đi kèm: giữ đúng cấu trúc `sao/` + `assets/fonts/` để url() tương đối còn đúng
  mkdir -p "public/$name/sao" "public/$name/assets/fonts"
  cp "$root"/sao/*.css "public/$name/sao/"
  cp "$root"/assets/fonts/*.ttf "public/$name/assets/fonts/" 2>/dev/null || true
done
{
  echo "// Sinh bởi scripts/build-web.sh từ storage/saola/ui-libraries.json. Đừng sửa."
  cat "$imports"
  echo "export const uiLibraryViews: Record<string, any> = {"
  cat "$entries"
  echo "};"
} > "$registry"
rm -f "$imports" "$entries"

cp "$theme/assets/css/app.css" public/app.css
npm exec --no -- vite build
