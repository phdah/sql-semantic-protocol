#!/usr/bin/env bash
set -euo pipefail

root=$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)
freeze="$root/docs/task-217-acceptance-freeze.json"
real_cargo=$(command -v cargo)
make_bin=$(command -v make)
floor=$(jq -r '.free_space_floor_kib' "$freeze")
expected_cleanup=$(jq -r '.cleanup_command | join(" ")' "$freeze")
tmp_root=${TMPDIR:-}
if [ -z "$tmp_root" ]; then
  if [ -d /tmp/opencode ]; then
    tmp_root=/tmp/opencode
  else
    tmp_root=/tmp
  fi
fi
tmp=$(mktemp -d "$tmp_root/task-217.XXXXXX")
trap 'rm -rf "$tmp"' EXIT

fail() {
  printf 'not ok - %s\n' "$*" >&2
  exit 1
}

pass() {
  printf 'ok - %s\n' "$*"
}

run_case() {
  local id=$1
  local initial_free=$2
  local post_cleanup_free=$3
  local cleanup=$4
  local expected_result=$5
  local case_dir="$tmp/$id"
  local fake_bin="$case_dir/bin"
  local target_dir="$case_dir/target"
  local command_log="$case_dir/check-commands.log"
  local cleanup_log="$case_dir/cleanup-command.log"
  local output="$case_dir/make-check.out"
  local clean_fail=0
  local status=0

  mkdir -p \
    "$fake_bin" \
    "$target_dir/debug/deps" \
    "$target_dir/debug/build/libduckdb-sys/cache/out" \
    "$target_dir/duckdb-download"
  printf 'Signature: 8a477f597d28d172789f06886806bc55\n' >"$target_dir/CACHEDIR.TAG"
  printf 'cargo artifact\n' >"$target_dir/debug/deps/generated.rlib"
  printf 'DuckDB shared library\n' >"$target_dir/debug/build/libduckdb-sys/cache/out/libduckdb.so"
  printf 'DuckDB header\n' >"$target_dir/debug/build/libduckdb-sys/cache/out/duckdb.h"
  printf 'duckdb cache\n' >"$target_dir/duckdb-download/libduckdb.so"
  printf 'dbt artifact\n' >"$target_dir/dbt-core-e2e.duckdb"
  printf 'conformance artifact\n' >"$target_dir/protocol-conformance-e2e.duckdb"
  : >"$command_log"
  : >"$cleanup_log"

  cat >"$fake_bin/df" <<'EOF'
#!/bin/sh
if [ -f "$CARGO_TARGET_DIR/debug/deps/generated.rlib" ]; then
  available=$INITIAL_FREE_KIB
else
  available=$POST_CLEAN_FREE_KIB
fi
printf 'Filesystem 1024-blocks Used Available Capacity Mounted on\n'
printf '/dev/fake 50000000 0 %s 0%% /\n' "$available"
EOF

  cat >"$fake_bin/cargo" <<'EOF'
#!/bin/sh
if [ "$1" = clean ]; then
  printf 'cargo %s\n' "$*" >>"$CLEANUP_LOG"
    if [ "$CLEAN_FAIL" = 1 ]; then
      exit 42
    fi
    "$REAL_CARGO" "$@"
    rm -f "$CARGO_TARGET_DIR/debug/deps/generated.rlib"
    rmdir "$CARGO_TARGET_DIR/debug/deps" "$CARGO_TARGET_DIR/debug" 2>/dev/null || true
    exit 0
fi
printf '%s\n' "$*" >>"$CHECK_COMMANDS_LOG"
EOF
  chmod +x "$fake_bin/df" "$fake_bin/cargo"

  if [ "$cleanup" = "profile-dev-failed" ]; then
    clean_fail=1
  fi

  if env \
    PATH="$fake_bin:$PATH" \
    CARGO_TARGET_DIR="$target_dir" \
    CHECK_COMMANDS_LOG="$command_log" \
    CLEANUP_LOG="$cleanup_log" \
    REAL_CARGO="$real_cargo" \
    INITIAL_FREE_KIB="$initial_free" \
    POST_CLEAN_FREE_KIB="$post_cleanup_free" \
    CLEAN_FAIL="$clean_fail" \
    "$make_bin" -C "$root" check CHECK_MIN_FREE_KIB="$floor" >"$output" 2>&1; then
    status=0
  else
    status=$?
  fi

  if [ "$expected_result" = "success" ]; then
    [ "$status" -eq 0 ] || fail "$id expected success, got $status: $(tail -n 8 "$output")"
    printf '%s\n' \
      'fmt --check' \
      'clippy --all-targets --all-features -- -D warnings' \
      'test' \
      'doc --no-deps' >"$case_dir/expected-commands.log"
    diff -u "$case_dir/expected-commands.log" "$command_log" ||
      fail "$id check targets did not run in the frozen order"
  else
    [ "$status" -ne 0 ] || fail "$id expected a fail-closed result"
    [ ! -s "$command_log" ] || fail "$id ran check targets after failing closed"
  fi

  if [ "$cleanup" = "not-run" ]; then
    [ ! -s "$cleanup_log" ] || fail "$id unexpectedly cleaned Cargo artifacts"
    [ -d "$target_dir/debug" ] || fail "$id removed Cargo artifacts above the floor"
  else
    [ -s "$cleanup_log" ] || fail "$id did not invoke Cargo cleanup"
    grep -Fxq "$expected_cleanup" "$cleanup_log" ||
      fail "$id used an unexpected cleanup scope"
  fi

  while IFS= read -r preserved_relative_path; do
    preserved_pattern="$target_dir/${preserved_relative_path#target/}"
    preserved_matches=$(compgen -G "$preserved_pattern" || true)
    [ -n "$preserved_matches" ] || fail "$id removed non-Cargo target data: $preserved_relative_path"
    while IFS= read -r preserved_path; do
      [ -e "$preserved_path" ] || fail "$id removed non-Cargo target data: $preserved_path"
    done <<<"$preserved_matches"
  done < <(jq -r '.preserved_target_paths[]' "$freeze")
  if [ "$cleanup" = "profile-dev" ] && [ -f "$target_dir/debug/deps/generated.rlib" ]; then
    fail "$id did not reclaim the package artifact"
  fi

  if [ "$expected_result" = "fail-before-check-targets" ]; then
    if [ "$cleanup" = "profile-dev" ]; then
      grep -Fq "make check needs at least $floor KiB free (available: $post_cleanup_free KiB)" "$output" ||
        fail "$id omitted the post-clean free-space diagnostic"
    else
      grep -Fq 'make check could not reclaim Cargo build artifacts' "$output" ||
        fail "$id omitted the cleanup-failure diagnostic"
    fi
  fi

  pass "$id $expected_result"
}

while IFS=$'\t' read -r id initial_free post_cleanup_free cleanup expected_result; do
  run_case "$id" "$initial_free" "$post_cleanup_free" "$cleanup" "$expected_result"
done < <(
  jq -r '.cases[] | [.id, .initial_free_kib, (.post_cleanup_free_kib // "null"), .cleanup, .expected_result] | @tsv' "$freeze"
)
