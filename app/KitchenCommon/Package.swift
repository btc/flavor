// swift-tools-version:5.3
// The swift-tools-version declares the minimum version of Swift required to build this package.

import PackageDescription

let package = Package(
    name: "KitchenCommon",
    platforms: [
        .macOS(.v10_15),
        .iOS("13.4")
    ],
    products: [
        // Products define the executables and libraries produced by a package, and make them visible to other packages.
        .library(
            name: "KitchenCommon",
            targets: ["KitchenCommon"]),
    ],
    dependencies: [
        .package(url: "https://github.com/stephencelis/SQLite.swift.git", from: "0.12.0"),
        .package(url: "https://github.com/garriguv/SQLiteMigrationManager.swift", from: "0.7.0"),
        .package(name: "SwiftProtobuf", url: "https://github.com/apple/swift-protobuf.git", from: "1.9.0"),
        .package(name: "SwiftPriorityQueue", url: "https://github.com/davecom/SwiftPriorityQueue", from: "1.3.1"),
        .package(url: "https://github.com/grpc/grpc-swift.git", from: "1.3.0"),
    ],
    targets: [
        // Targets are the basic building blocks of a package. A target can define a module or a test suite.
        // Targets can depend on other targets in this package, and on products in packages which this package depends on.
        .target(
            name: "KitchenCommon",
            dependencies: [
                .product(name: "GRPC", package: "grpc-swift"),
                .product(name: "SQLiteMigrationManager", package: "SQLiteMigrationManager.swift"),
                .product(name: "SQLite", package: "SQLite.swift"),
                "SwiftProtobuf",
                "SwiftPriorityQueue",
            ]
        ),
        .testTarget(
            name: "KitchenCommonTests",
            dependencies: ["KitchenCommon"]
        )
    ]
)
