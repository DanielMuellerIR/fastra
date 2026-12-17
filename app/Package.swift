// swift-tools-version: 5.10
import PackageDescription

let package = Package(
    name: "Fastra",
    defaultLocalization: "de",
    platforms: [.macOS(.v14)],
    products: [
        .executable(name: "Fastra", targets: ["Fastra"]),
        .executable(name: "fastra-diff", targets: ["FastraDiffCLI"]),
        .executable(name: "fastra-control", targets: ["FastraControlCLI"])
    ],
    dependencies: [
        .package(url: "https://github.com/CodeEditApp/CodeEditSourceEditor", from: "0.15.0"),
        .package(url: "https://github.com/CodeEditApp/CodeEditLanguages",   from: "0.1.20"),
        // Transitive Abhängigkeit von CodeEditSourceEditor — hier explizit
        // deklariert, damit der Selbsttest `./selftest.sh jump` die echte
        // Editor-Selektion (`TextView.selectedRange()`) typsicher zurücklesen
        // kann. Version an den bereits resolveten Stand gepinnt (0.12.1), die
        // Auflösung bleibt dadurch ein No-op.
        .package(url: "https://github.com/CodeEditApp/CodeEditTextView",     from: "0.12.1"),
        // RegEx-Token-Highlighting (Phase 3): die offizielle tree-sitter-
        // Grammatik für reguläre Ausdrücke. Exakt gepinnt — die Grammatik
        // definiert unsere Token-Typen (node-types.json), ein stiller Bump
        // könnte das Mapping in RegexTokenizer brechen. Achtung Tag-Falle:
        // v1.0.0 ist ein altes Tag von 2023 ohne Swift-Binding; die aktuelle
        // Release-Linie ist 0.2x (v0.25.0 = 2025-09, mit Package.swift).
        .package(url: "https://github.com/tree-sitter/tree-sitter-regex", exact: "0.25.0"),
        // RegexTokenizer benötigt die Parser- und Node-API von SwiftTreeSitter.
        // Der frühere Tag 0.25.0 fehlt upstream. Dieselbe Revision direkt
        // verwenden, damit auch ein frischer Checkout ohne Tag-Cache baut.
        .package(url: "https://github.com/ChimeHQ/SwiftTreeSitter",
                 revision: "08ef81eb8620617b55b08868126707ad72bf754f"),
        // Markdown-Vorschau: direkter GFM-Parser für Tabellen, Task-Listen,
        // Durchstreichungen und Code-Blöcke. Die direkte Einbindung ist nötig,
        // damit dieselbe Extension-Liste vom Parser bis zum HTML-Renderer reicht.
        .package(url: "https://github.com/swiftlang/swift-cmark", from: "0.4.0"),
        // Der Updater tauscht die installierte App aus und wird deshalb exakt
        // gepinnt. Versionssprünge werden bewusst geprüft statt still aufgelöst.
        .package(url: "https://github.com/sparkle-project/Sparkle", exact: "2.9.4"),
    ],
    targets: [
        .systemLibrary(name: "CRemoveFile"),
        .target(name: "FastraDiffProtocol"),
        .target(name: "FastraControlProtocol"),
        .target(name: "FastraPatternSyntax"),
        .executableTarget(name: "FastraControlCLI", dependencies: ["FastraControlProtocol", "FastraDiffProtocol"]),
        .executableTarget(name: "FastraDiffCLI", dependencies: ["FastraDiffProtocol"]),
        // Kleine lokale cmark-Inline-Erweiterung für `==Textmarker==`.
        // Sie nutzt die öffentliche Extension-API und verändert den gepinnten
        // Dependency-Checkout nicht.
        .target(
            name: "FastraMarkdownMark",
            dependencies: [
                .product(name: "cmark-gfm", package: "swift-cmark"),
            ],
            path: "Sources/FastraMarkdownMark",
            publicHeadersPath: "include"
        ),
        .executableTarget(
            name: "Fastra",
            dependencies: [
                "CRemoveFile",
                "FastraMarkdownMark",
                "FastraDiffProtocol",
                "FastraControlProtocol",
                "FastraPatternSyntax",
                .product(name: "CodeEditSourceEditor", package: "CodeEditSourceEditor"),
                .product(name: "CodeEditLanguages",    package: "CodeEditLanguages"),
                .product(name: "CodeEditTextView",     package: "CodeEditTextView"),
                .product(name: "TreeSitterRegex",      package: "tree-sitter-regex"),
                .product(name: "SwiftTreeSitter",      package: "SwiftTreeSitter"),
                .product(name: "cmark-gfm",            package: "swift-cmark"),
                .product(name: "cmark-gfm-extensions", package: "swift-cmark"),
                .product(name: "Sparkle",              package: "Sparkle"),
            ],
            resources: [
                .process("Resources")
            ],
            linkerSettings: [
                .unsafeFlags([
                    "-Xlinker", "-sectcreate",
                    "-Xlinker", "__TEXT",
                    "-Xlinker", "__info_plist",
                    "-Xlinker", "Info.plist",
                    // SwiftPM setzt für Binär-Targets nur @loader_path.
                    // Das fertige Bundle legt Sparkle standardkonform unter
                    // Contents/Frameworks ab, daher braucht Fastra diesen rpath.
                    "-Xlinker", "-rpath",
                    "-Xlinker", "@loader_path/../Frameworks"
                ])
            ]
        ),
        .testTarget(
            name: "FastraTests",
            dependencies: ["Fastra", "FastraDiffProtocol", "FastraControlProtocol", "FastraPatternSyntax"],
            resources: [
                .copy("Support/Fixtures/FourDTheme")
            ]
        ),
    ]
)
