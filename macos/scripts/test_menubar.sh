#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")/.."
mkdir -p .build/menubar-tests
sed '/^if CommandLine.arguments.contains("--diagnostics")/,$d' Sources/Codot/main.swift > .build/menubar-tests/main.swift
cat Tests/CodotTests/MenuBarTests.swift >> .build/menubar-tests/main.swift
swiftc -module-cache-path .build/clang-module-cache -swift-version 6 Sources/Codot/{Installation,Services,Panel,ClaudeDesktop,Antigravity}.swift .build/menubar-tests/main.swift -o .build/menubar-tests/check
.build/menubar-tests/check "$@"
