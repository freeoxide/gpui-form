#!/usr/bin/env bash
set -euo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$root"
source scripts/publish-state.sh

: "${PUBLISH_SET:?set PUBLISH_SET to the crates to publish, dependencies first}"
dry_run="${PUBLISH_DRY_RUN:-false}"
user_agent="gpui-form-publish-workflow/0.1 (https://github.com/freeoxide/gpui-form)"
plan="publish-plan.txt"
dispositions="publish-dispositions.txt"
rate_limit_max_attempts="${RATE_LIMIT_MAX_ATTEMPTS:-5}"
transient_max_attempts="${TRANSIENT_MAX_ATTEMPTS:-3}"
index_wait_secs="${INDEX_WAIT_SECS:-120}"

version_for() {
  python3 -c 'import json,sys; ps=json.load(open("metadata.json"))["packages"]; print(next(p["version"] for p in ps if p["name"]==sys.argv[1]))' "$1"
}

record() {
  printf '%s\t%s\t%s\n' "$1" "$2" "$3" >> "$dispositions"
}

http_get() {
  local url="$1" body_file="$2" attempt status
  for attempt in 1 2 3; do
    if status="$(curl -sS --max-time 30 -A "$user_agent" -o "$body_file" -w '%{http_code}' "$url")"; then
      printf '%s' "$status"
      return 0
    fi
    sleep "$((attempt * 10))"
  done
  printf 'unreachable'
}

classify_crate() {
  local crate="$1" version="$2" body_file class status api_class
  body_file="$(mktemp)"
  status="$(http_get "https://index.crates.io/$(publish_state::index_prefix "$crate")" "$body_file")"
  class="$(publish_state::classify "$status" "$version" "$(cat "$body_file" 2>/dev/null || true)")"
  if [[ "$class" == "new" || "$class" == "update" ]]; then
    status="$(http_get "https://crates.io/api/v1/crates/${crate}" "$body_file")"
    api_class="$(publish_state::classify_api "$status" "$version" "$(cat "$body_file" 2>/dev/null || true)")"
    case "$api_class" in
      skip) class="skip" ;;
      regress:*|unresolved:*) class="$api_class" ;;
      update) if [[ "$class" == "new" ]]; then class="update"; fi ;;
    esac
  fi
  rm -f "$body_file"
  printf '%s' "$class"
}

changelog_heading_present() {
  grep -qF "## [${1}]" CHANGELOG.md
}

index_has_version() {
  local crate="$1" version="$2" body_file status found=1
  body_file="$(mktemp)"
  status="$(http_get "https://index.crates.io/$(publish_state::index_prefix "$crate")" "$body_file")"
  if [[ "$status" == 200 ]] && grep -qF "\"vers\":\"${version}\"" "$body_file"; then
    found=0
  fi
  rm -f "$body_file"
  return "$found"
}

wait_until_indexed() {
  local crate="$1" version="$2" deadline
  deadline=$(( SECONDS + index_wait_secs ))
  until index_has_version "$crate" "$version"; do
    if (( SECONDS >= deadline )); then
      echo "error: ${crate} ${version} absent from the sparse index after ${index_wait_secs}s" >&2
      return 1
    fi
    sleep 5
  done
}

remote_has_tag() {
  [[ -n "$(git ls-remote --tags origin "refs/tags/$1")" ]]
}

preflight_crate() {
  local crate="$1" version="$2" class="$3"
  case "$class" in
    skip) ;;
    new|update)
      if ! changelog_heading_present "$version"; then
        echo "error: ${crate} ${version} has no '## [${version}]' heading in the root CHANGELOG.md; move the entry out of [Unreleased] before publishing (see docs/publishing.md)" >&2
        return 1
      fi
      ;;
    regress*)
      echo "error: the registry already has ${class#regress:} of ${crate}, newer than this run's ${version}; refusing to publish an older version" >&2
      return 1
      ;;
    *)
      echo "error: could not classify ${crate} ${version} against the registry (${class})" >&2
      return 1
      ;;
  esac
}

make_plan() {
  local crate version class failed=0
  : > "$plan"
  for crate in $PUBLISH_SET; do
    version="$(version_for "$crate")"
    class="$(classify_crate "$crate" "$version")"
    printf '%s\t%s\t%s\n' "$crate" "$version" "$class" | tee -a "$plan"
    preflight_crate "$crate" "$version" "$class" || failed=1
  done
  if (( failed )); then
    echo "preflight failed; nothing was uploaded" >&2
    return 1
  fi
}

plan_has_work() {
  local crate version class
  while IFS=$'\t' read -r crate version class; do
    if [[ "$class" != "skip" ]] || ! remote_has_tag "${crate}-v${version}"; then
      return 0
    fi
  done < "$plan"
  return 1
}

verify_dry_run() {
  local crate="$1" version="$2" class="$3" log intra_set
  intra_set="$(printf '%s' "$PUBLISH_SET" | tr -s ' ' '|')"
  log="$(mktemp)"
  if cargo publish --dry-run -p "$crate" 2>&1 | tee "$log"; then
    record "$crate" "$version" "would-publish-${class}"
  elif grep -qE "no matching package named \`(${intra_set})\` found|failed to select a version for the requirement \`(${intra_set}) = " "$log"; then
    echo "::warning::publish dry-run order-blocked for ${crate} (intra-set dep not on crates.io at the required version)"
    record "$crate" "$version" "dry-run-order-blocked"
  else
    echo "error: publish dry-run failed for ${crate} for a reason other than order-blocking" >&2
    record "$crate" "$version" "failed:dry-run"
    rm -f "$log"
    return 1
  fi
  rm -f "$log"
}

record_when_indexed() {
  local crate="$1" version="$2" class="$3"
  if wait_until_indexed "$crate" "$version"; then
    record "$crate" "$version" "published-${class}"
    return 0
  fi
  return 1
}

fail_upload() {
  local crate="$1" version="$2" kind="$3" message="$4"
  echo "error: ${message}" >&2
  record "$crate" "$version" "failed:${kind}"
  return 1
}

upload_crate() {
  local crate="$1" version="$2" class="$3"
  local log body wait_secs rate_attempts=0 transient_attempts=0
  echo "==> publishing ${crate} ${version} (${class})"
  if ! env -u CARGO_REGISTRY_TOKEN cargo publish --dry-run -p "$crate"; then
    fail_upload "$crate" "$version" "dry-run" "packaging ${crate} failed"
    return 1
  fi
  while :; do
    log="$(mktemp)"
    if cargo publish --no-verify -p "$crate" 2>&1 | tee "$log"; then
      rm -f "$log"
      record_when_indexed "$crate" "$version" "$class" || fail_upload "$crate" "$version" "index-wait" "${crate} never reached the index"
      return
    fi
    body="$(cat "$log")"
    rm -f "$log"
    case "$(publish_state::error_kind "$body")" in
      auth)
        echo "error: crates.io rejected the ${crate} upload as an auth failure (401/403/credential); CARGO_REGISTRY_TOKEN is missing, expired, or lacks scope; aborting the whole run" >&2
        exit 1
        ;;
      rate-limit)
        rate_attempts=$((rate_attempts + 1))
        if (( rate_attempts >= rate_limit_max_attempts )); then
          fail_upload "$crate" "$version" "rate-limit" "${crate} still rate-limited after ${rate_attempts} attempts; re-dispatch this workflow after the window closes to resume"
          return 1
        fi
        wait_secs="$(publish_state::retry_after_seconds "$body")" || wait_secs=60
        echo "${crate}: crates.io rate window open (429, attempt ${rate_attempts}/${rate_limit_max_attempts}); sleeping ${wait_secs}s past it"
        sleep "$wait_secs"
        ;;
      transient)
        transient_attempts=$((transient_attempts + 1))
        if (( transient_attempts >= transient_max_attempts )); then
          fail_upload "$crate" "$version" "transient" "${crate} hit a transient error ${transient_attempts} times; re-dispatch this workflow to resume"
          return 1
        fi
        echo "${crate}: transient error, retrying in $((transient_attempts * 10))s (attempt ${transient_attempts}/${transient_max_attempts})"
        sleep "$((transient_attempts * 10))"
        ;;
      *)
        record_when_indexed "$crate" "$version" "$class" || fail_upload "$crate" "$version" "cargo" "cargo publish failed for ${crate} ${version}"
        return
        ;;
    esac
  done
}

run_plan() {
  local crate version class
  : > "$dispositions"
  while IFS=$'\t' read -r crate version class <&3; do
    if [[ "$class" == "skip" ]]; then
      echo "==> ${crate} ${version} already indexed, skipping"
      record "$crate" "$version" "skipped-already-indexed"
    elif [[ "$dry_run" == "true" ]]; then
      verify_dry_run "$crate" "$version" "$class" || return 1
    elif ! upload_crate "$crate" "$version" "$class"; then
      echo "publish stopped at the first failed crate; later crates were not attempted" >&2
      return 1
    fi
  done 3< "$plan"
}

push_tags() {
  local crate version disposition tag
  if [[ ! -f "$dispositions" ]]; then
    echo "no publish dispositions recorded; nothing to tag"
    return 0
  fi
  while IFS=$'\t' read -r crate version disposition; do
    case "$disposition" in
      published-new|published-update|skipped-already-indexed) ;;
      *) continue ;;
    esac
    tag="${crate}-v${version}"
    if remote_has_tag "$tag"; then
      echo "tag ${tag} exists on the remote, skipping"
      continue
    fi
    git rev-parse -q --verify "refs/tags/${tag}" >/dev/null || git tag "$tag"
    git push origin "refs/tags/${tag}"
  done < "$dispositions"
}

summarize() {
  local crate not_attempted=0
  if [[ ! -f "$dispositions" ]]; then
    echo "error: no publish dispositions recorded; the run did not reach the publish loop" >&2
    return 1
  fi
  awk -F'\t' '{ printf "%-40s %-10s %s\n", $1, $2, $3 }' "$dispositions"
  for crate in $PUBLISH_SET; do
    if ! cut -f1 "$dispositions" | grep -qx "$crate"; then
      printf '%-40s %-10s %s\n' "$crate" "-" "not attempted"
      not_attempted=1
    fi
  done
  if (( not_attempted )) || awk -F'\t' '$3 ~ /^failed/ { found = 1 } END { exit found ? 0 : 1 }' "$dispositions"; then
    echo "run result: FAILED" >&2
    return 1
  fi
  echo "run result: OK"
}

case "${1:-}" in
  plan) make_plan ;;
  pending) plan_has_work ;;
  run) run_plan ;;
  tag) push_tags ;;
  summary) summarize ;;
  *)
    echo "usage: $0 plan|pending|run|tag|summary" >&2
    exit 2
    ;;
esac
