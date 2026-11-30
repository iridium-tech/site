#!/usr/bin/env bash
set -euo pipefail

if [[ $# -lt 1 || $# -gt 2 || ( $# -eq 2 && $2 != --force ) ]]; then
  echo "usage: just icon <phosphor-name> [--force]" >&2
  exit 1
fi

name=$1
if [[ ! $name =~ ^[a-z][a-z0-9]*(-[a-z0-9]+)*$ ]]; then
  echo "error: expected a lowercase Phosphor icon name, e.g. arrow-right" >&2
  exit 1
fi

module=${name//-/_}
icons_dir=src/templates/components/icons
target=$icons_dir/$module.rs
mod_file=$icons_dir/mod.rs

if [[ -e $target && ${2:-} != --force ]]; then
  echo "error: $target already exists (use --force to overwrite)" >&2
  exit 1
fi

url="https://raw.githubusercontent.com/phosphor-icons/core/main/assets/regular/$name.svg"
svg=$(curl -fsSL "$url") || {
  echo "error: could not download Phosphor icon $name" >&2
  exit 1
}
if [[ $svg != *'viewBox="0 0 256 256"'* ]] ||
   grep -Eq '<(circle|ellipse|rect|line|polyline|polygon|g|defs|mask|linearGradient|radialGradient)\b' <<<"$svg"; then
  echo "error: expected a path-only SVG with viewBox 0 0 256 256" >&2
  exit 1
fi

paths=()
while IFS= read -r path; do
  paths+=("$path")
done < <(grep -Eo '<path[[:space:]][^>]*' <<<"$svg" |
  sed -nE 's/.*[[:space:]]d="([Mm][MmZzLlHhVvCcSsQqTtAa0-9.,+eE[:space:]-]*)".*/\1/p')
if [[ ${#paths[@]} -eq 0 ]]; then
  echo "error: no SVG path data found for $name" >&2
  exit 1
fi

generated=$(
  {
    printf 'use maud::{Markup, html};\n\npub fn %s(class: &str) -> Markup {\n' "$module"
    printf '    html! {\n        svg class=(format!("shrink-0 fill-current {class}")) viewBox="0 0 256 256" aria-hidden="true" {\n'
    printf '            path d="%s";\n' "${paths[@]}"
    printf '        }\n    }\n}\n'
  } | rustfmt --emit stdout
)
printf '%s\n' "$generated" >"$target"

if ! grep -Fxq "mod $module;" "$mod_file"; then
  printf '#[allow(dead_code)]\nmod %s;\n' "$module" >>"$mod_file"
fi
if ! grep -Fxq "pub use $module::$module;" "$mod_file"; then
  printf '#[allow(unused_imports)]\npub use %s::%s;\n' "$module" "$module" >>"$mod_file"
fi

echo "added Phosphor icon: $target"
