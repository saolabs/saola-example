#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."

platform=${1:-macos}
shift || true

case "$platform" in
    macos)
        exec cargo run -- saola:build main:ios --platform macos "$@"
        ;;
    ios)
        exec cargo run -- saola:build main:ios "$@"
        ;;
    android)
        exec cargo run -- saola:build main:android "$@"
        ;;
    *)
        echo "Usage: $0 [macos|ios|android] [saola:build flags...]" >&2
        exit 2
        ;;
esac
