#!/usr/bin/env bash
# Caminho único AIOA do css-auy. stdout é dado; stderr é log.
set -euo pipefail

command="${1:-}"
if [ "$#" -gt 0 ]; then
    shift
fi

case "$command" in
    all)
        cargo test --workspace --locked
        cargo test -p css-auy --features audit,macros,tailwind --locked
        cargo run --quiet --locked -p css-auy-repo -- verify --all --strict
        ;;
    test)
        cargo run --quiet --locked -p css-auy-repo -- test "$@"
        ;;
    verify|gen|index|ctx|run|replay|measure|demo|golden)
        cargo run --quiet --locked -p css-auy-repo -- "$command" "$@"
        ;;
    *)
        cargo run --quiet --locked -p css-auy-repo -- "$command" "$@"
        ;;
esac
