// swift-tools-version: 6.0
import PackageDescription

let package = Package(
    name: "RiceMathDynamics",
    products: [
        .library(name: "RiceMathDynamics", targets: ["RiceMathDynamics"]),
        .executable(name: "RiceMathDynamicsExample", targets: ["RiceMathDynamicsExample"]),
    ],
    targets: [
        .systemLibrary(name: "CRiceMathDynamics", path: "Sources/CRiceMathDynamics"),
        .target(name: "RiceMathDynamics", dependencies: ["CRiceMathDynamics"]),
        .executableTarget(name: "RiceMathDynamicsExample", dependencies: ["RiceMathDynamics"]),
        .testTarget(
            name: "RiceMathDynamicsTests",
            dependencies: ["RiceMathDynamics", "CRiceMathDynamics"],
            path: "tests/RiceMathDynamicsTests"
        ),
    ],
    swiftLanguageModes: [.v6]
)
