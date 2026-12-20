// swift-tools-version: 6.0

import PackageDescription

let package = Package(
    name: "Codot",
    platforms: [
        .macOS(.v13)
    ],
    products: [
        .executable(name: "Codot", targets: ["Codot"])
    ],
    targets: [
        .executableTarget(
            name: "Codot"
        )
    ]
)
