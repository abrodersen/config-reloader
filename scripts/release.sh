#!/usr/bin/env bash
set -e

cargo release --no-confirm --no-publish $(convco version --bump) --execute
