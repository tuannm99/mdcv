#!/bin/sh
# A stand-in for the real `mmdc` binary, used only by mdcv-diagram's own test suite.
#
# Real `mmdc`/Chromium cannot be installed in this sandbox (no network access to
# fetch headless Chromium through the sandbox's proxy — verified, not assumed). This
# script lets `MmdcBackend`'s *own* logic (argv construction, stdout/stderr capture,
# exit-code handling, timeout enforcement, artifact validation) be exercised with a
# real subprocess, without needing Mermaid/Chromium to actually be present. It never
# parses Mermaid syntax — it only inspects the fixed sentinel strings below, written
# directly into the `.mmd` input by the Rust tests that use it.
set -eu

if [ "${1:-}" = "--version" ]; then
  echo "10.6.1-fake"
  exit 0
fi

input=""
output=""
while [ $# -gt 0 ]; do
  case "$1" in
    -i) input="$2"; shift 2 ;;
    -o) output="$2"; shift 2 ;;
    -t|-b|-w|-H|-s|-c|-C|-p) shift 2 ;;
    *) shift ;;
  esac
done

content=$(cat "$input")

case "$content" in
  *FAIL_SYNTAX*)
    echo "Parse error on line 1: unexpected token" >&2
    exit 1
    ;;
  *HANG*)
    sleep 5
    ;;
esac

case "$content" in
  *EMPTY_OUTPUT*)
    : > "$output"
    exit 0
    ;;
esac

case "$output" in
  *.svg)
    printf '<svg xmlns="http://www.w3.org/2000/svg"><rect width="10" height="10"/></svg>' > "$output"
    ;;
  *.png)
    # Octal escapes, not `\xHH` — dash's printf builtin doesn't support hex escapes.
    printf '\211PNG\r\n\032\n0123456789' > "$output"
    ;;
  *)
    printf 'unknown output extension' > "$output"
    ;;
esac
exit 0
