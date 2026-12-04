#!/usr/bin/env bash
# Demo reproducible: 10 logs de CI sintéticos con un error sembrado y señuelos que dicen "error".
set -euo pipefail
bin="$1"
gen="$2"
mkdir -p demo-out
"$gen" > demo-out/markers.tsv

echo "### vista comprimida de un log (cargo, 1 error entre $(wc -l < demo-out/cargo-compile.log) líneas)"
"$bin" demo-out/cargo-compile.log --baseline demo-out/cargo-compile.green.log --top 5 --table 5
echo
printf '%-18s %7s %8s %8s  %s\n' escenario líneas mostradas compres. "1ª destacada"
fails=0
while IFS=$'\t' read -r name marker; do
  log="demo-out/$name.log"
  out=$("$bin" "$log" --baseline "demo-out/$name.green.log" --top 5)
  total=$(wc -l < "$log")
  shown=$(printf '%s\n' "$out" | wc -l)
  first=$(printf '%s\n' "$out" | sed -n '4p' | sed 's/^ *[0-9]* *//' | cut -c1-60)
  printf '%-18s %7d %8d %7d×  %s\n' "$name" "$total" "$shown" $((total / shown)) "$first"
  printf '%s\n' "$out" | sed -n '4,13p' | grep -qF -- "$marker" || { echo "  ✗ el error sembrado no está en el top 5"; fails=$((fails + 1)); }
  set +e
  "$bin" "$log" --baseline "demo-out/$name.green.log" --fail-if-new > /dev/null 2>&1
  rc=$?
  set -e
  [ "$rc" -eq 2 ] || { echo "  ✗ --fail-if-new devolvió $rc (esperado 2)"; fails=$((fails + 1)); }
done < demo-out/markers.tsv
echo
echo "fallas de la demo: $fails"
[ "$fails" -eq 0 ]
