import KmRemoteNative

/// Every sentence of the app, from the Rust catalogs, in the person's language.
///
/// `store.words("tab-songs")` is one. **Write the key out, right after the bracket**: that is how
/// `task lint:native-words` finds it and checks that the catalog has it.
struct Wording {
    private let catalog: Words

    init(_ catalog: Words) { self.catalog = catalog }

    /// The device's languages, for a screen that is drawn before the session is open.
    init(languages: [String]) { catalog = Words.forLanguages(languages: languages) }

    func callAsFunction(_ key: String) -> String { catalog.text(key: key) }

    func callAsFunction(_ key: String, _ values: [String: WordValue]) -> String {
        catalog.textWith(key: key, values: values)
    }
}

extension WordValue {
    static func count(_ number: some BinaryInteger) -> WordValue { .number(number: Int64(number)) }
}

/// Sentences that name the phone or its camera, and their other form on a Mac.
extension Wording {
    #if os(macOS)
    var accessLevel: String { words("native-access-level") }
    var addASinger: String { words("native-singer-add") }
    var packagesHint: String { words("native-packages-hint") }
    func pointAt(_ folder: [String: WordValue]) -> String { words("native-camera-hold", folder) }
    #else
    var accessLevel: String { words("access-level") }
    var addASinger: String { words("singer-add") }
    var packagesHint: String { words("packages-shown-hint") }
    func pointAt(_ folder: [String: WordValue]) -> String { words("share-point-at", folder) }
    #endif

    /// Itself, so that the check finds the keys above.
    private var words: Wording { self }
}
