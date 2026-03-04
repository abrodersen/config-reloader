#!/usr/bin/env bash
# Copyright (c) 2024 Aaron Brodersen. All rights reserved.
# Licensed under the MIT license. See LICENSE file for details.

set -e

cargo release --no-confirm --no-publish $(convco version --bump) --execute
