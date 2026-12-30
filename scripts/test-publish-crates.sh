#!/usr/bin/env bash
set -euo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT
mkdir -p "$work/bin" "$work/scripts"
cp "$root/scripts/publish-crates.sh" "$root/scripts/publish-state.sh" "$work/scripts/"

cat > "$work/bin/curl" <<'SH'
#!/usr/bin/env bash
while (( $# )); do
  case "$1" in -o) out="$2"; shift ;; https://*) url="$1" ;; esac
  shift
done
case "$url" in
  https://index.crates.io/*) printf '{"vers":"%s"}\n' $INDEXED > "$out" ;;
  *) printf '{"versions":[{"num":"%s"}]}' "${INDEXED##* }" > "$out"; printf '%s' "${API_STATUS:-200}"; exit ;;
esac
printf 200
SH
cat > "$work/bin/git" <<'SH'
#!/usr/bin/env bash
if [[ "$1" == ls-remote && -n "${TAGGED:-}" ]]; then echo "sha $4"; fi
if [[ "$1" == push ]]; then echo "$3" >> pushed.txt; fi
SH
cat > "$work/bin/cargo" <<'SH'
#!/usr/bin/env bash
echo "$* token=${CARGO_REGISTRY_TOKEN:-none}" >> cargo.txt
if [[ "$*" != *--dry-run* && -n "${UPLOAD_ERROR:-}" ]]; then echo "$UPLOAD_ERROR"; exit 1; fi
SH
chmod +x "$work/bin/"*
export PATH="$work/bin:$PATH" PUBLISH_SET="one two" INDEX_WAIT_SECS=0
printf '{"packages":[{"name":"one","version":"0.2.0"},{"name":"two","version":"0.2.0"}]}' > "$work/metadata.json"

failures=0
expect() {
  local title="$1" want="$2" got=0
  shift 2
  (cd "$work" && "$@") >"$work/out.txt" 2>&1 || got=$?
  if [[ "$got" == "$want" ]]; then
    echo "ok $title"
  else
    echo "not ok $title: want exit $want got $got" >&2
    cat "$work/out.txt" >&2
    failures=$((failures + 1))
  fi
}
crates="$work/scripts/publish-crates.sh"

printf '# Changelog\n' > "$work/CHANGELOG.md"
expect "an indexed version passes the preflight without a heading" 0 env INDEXED="0.1.0 0.2.0" "$crates" plan
expect "indexed and tagged crates leave nothing to do" 1 env TAGGED=1 "$crates" pending
expect "a missing tag is work" 0 "$crates" pending
expect "indexed crates are never uploaded" 0 "$crates" run
expect "no cargo command ran for them" 1 test -e cargo.txt
expect "the missing tags are pushed" 0 "$crates" tag
expect "one tag was pushed per crate" 0 test "$(sort -u "$work/pushed.txt" | wc -l | tr -d ' ')" = 2
expect "an older registry with no heading stops the run" 1 env INDEXED=0.1.0 "$crates" plan
expect "a newer registry stops the run" 1 env INDEXED=0.3.0 "$crates" plan

printf '## [0.2.0]\n' >> "$work/CHANGELOG.md"
expect "a new version with a heading passes the preflight" 0 env INDEXED=0.1.0 "$crates" plan
expect "a registry API failure stops the run" 1 env INDEXED=0.1.0 API_STATUS=503 "$crates" plan
expect "the plan is rebuilt after the failure" 0 env INDEXED=0.1.0 "$crates" plan
expect "a new version is work" 0 env TAGGED=1 "$crates" pending
expect "a dry run packages every crate" 0 env PUBLISH_DRY_RUN=true "$crates" run
expect "a dry run uploads nothing" 1 grep -qv -- --dry-run cargo.txt
expect "a dry run passes the summary" 0 "$crates" summary
expect "a fatal upload error stops the run" 1 env INDEXED=0.1.0 UPLOAD_ERROR=broken "$crates" run
expect "the summary fails after a failed upload" 1 "$crates" summary
expect "an auth error stops the run" 1 env INDEXED=0.1.0 UPLOAD_ERROR="status 403 Forbidden" "$crates" run
rm "$work/cargo.txt"
expect "uploaded crates are recorded" 0 env INDEXED="0.1.0 0.2.0" CARGO_REGISTRY_TOKEN=stub "$crates" run
expect "packaging runs without the token" 0 test "$(grep -c -- "--dry-run.*token=none" "$work/cargo.txt")" = 2
expect "the upload does not build with the token" 0 test "$(grep -c -- "--no-verify.*token=stub" "$work/cargo.txt")" = 2
expect "no other cargo command saw the token" 0 test "$(grep -c "token=stub" "$work/cargo.txt")" = 2
expect "the summary passes after the uploads" 0 "$crates" summary

exit "$((failures > 0))"
