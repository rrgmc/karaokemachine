import SwiftUI

#if DEBUG
import CoreImage

/// Stands in for a camera, which the simulator does not have. `-camera refused`, `missing` or `failed` is
/// that state, and `-camera <file>` holds a picture in front of it.
private final class CameraStandIn: CodeCamera {
    private let file: String?

    init(_ asked: String) {
        let still = State.allCases.first { "\($0)" == asked }
        file = still == nil ? asked : nil
        super.init()
        state = still ?? .running
    }

    override func start(_ found: @escaping @MainActor (String) -> Void) {
        guard let file, let code = Self.code(in: URL(filePath: file)) else { return }
        Task {
            // Long enough to see the picture.
            try? await Task.sleep(for: .seconds(2))
            found(code)
        }
    }

    override func stop() {}

    override var picture: AnyView {
        guard let file, let provider = CGDataProvider(url: URL(filePath: file) as CFURL),
            let image = CGImage(
                pngDataProviderSource: provider, decode: nil, shouldInterpolate: false, intent: .defaultIntent)
        else { return AnyView(Color.black) }
        return AnyView(Image(decorative: image, scale: 1).resizable().scaledToFit())
    }

    /// What a picture of a code holds, as the system's own detector reads it.
    static func code(in file: URL) -> String? {
        guard let image = CIImage(contentsOf: file) else { return nil }
        return CodePictures.read(image)
    }
}

/// Reads a code in a picture, for a test and for the stand-in.
enum CodePictures {
    static func read(_ image: CIImage) -> String? {
        let detector = CIDetector(
            ofType: CIDetectorTypeQRCode, context: nil, options: [CIDetectorAccuracy: CIDetectorAccuracyHigh])
        return detector?.features(in: image).lazy.compactMap { ($0 as? CIQRCodeFeature)?.messageString }.first
    }
}
#endif

extension CodeCamera {
    /// The device's camera. A debug build may be started with something in its place.
    static var standard: CodeCamera {
        #if DEBUG
        if let asked = UserDefaults.standard.string(forKey: "camera") { return CameraStandIn(asked) }
        #endif
        return CodeCamera()
    }
}
