import AVFoundation
import Observation
import SwiftUI
#if os(macOS)
import Vision
#endif

/// The camera that reads a folder's code.
///
/// **AVFoundation and not VisionKit's scanner**, which does not run on every device with iOS 17. It reads
/// QR codes alone, keeps no picture, and is on only while a screen asks for it.
@MainActor @Observable
class CodeCamera {
    enum State: CaseIterable {
        case starting, running
        /// The person did not allow it.
        case refused
        /// The device has none.
        case missing
        case failed
    }

    var state = State.starting
    @ObservationIgnored private var feed: CameraFeed?
    @ObservationIgnored private var starting: Task<Void, Never>?

    /// Starts the camera, and says what each code holds. The same code again is not said twice.
    func start(_ found: @escaping @MainActor (String) -> Void) {
        guard starting == nil else { return }
        state = .starting
        starting = Task { [weak self] in await self?.open(found) }
    }

    func stop() {
        starting?.cancel()
        starting = nil
        feed?.stop()
        feed = nil
    }

    /// Somebody may leave at each wait, and the camera then stays off.
    private func open(_ found: @escaping @MainActor (String) -> Void) async {
        guard let device = CameraFeed.device else {
            state = .missing
            return
        }
        let isAllowed = await AVCaptureDevice.requestAccess(for: .video)
        guard !Task.isCancelled else { return }
        guard isAllowed else {
            state = .refused
            return
        }
        let feed = CameraFeed(device: device, found: found) { [weak self] in self?.state = .failed }
        self.feed = feed
        let isRunning = await feed.start()
        if !Task.isCancelled { state = isRunning ? .running : .failed }
    }

    /// What the camera sees.
    var picture: AnyView {
        if let feed { AnyView(CameraPicture(feed: feed)) } else { AnyView(Color.clear) }
    }

    /// The page of the system's settings where the person allows it.
    static var settings: URL {
        #if os(macOS)
        URL(string: "x-apple.systempreferences:com.apple.preference.security?Privacy_Camera")!
        #else
        LocalNetwork.settings
        #endif
    }
}

/// The capture itself. It works on a queue of its own, because starting it takes a moment.
///
/// `@unchecked`: the session is set up and started on that queue alone, and `last` is read there too.
private final class CameraFeed: NSObject, @unchecked Sendable {
    /// The back camera, or the only one.
    static var device: AVCaptureDevice? {
        AVCaptureDevice.default(.builtInWideAngleCamera, for: .video, position: .back)
            ?? AVCaptureDevice.default(for: .video)
    }

    let device: AVCaptureDevice
    let session = AVCaptureSession()
    private let queue = DispatchQueue(label: "code-camera")
    private let found: @MainActor (String) -> Void
    private var last = ""
    private var failures: (any NSObjectProtocol)?

    init(
        device: AVCaptureDevice, found: @escaping @MainActor (String) -> Void,
        failed: @escaping @MainActor () -> Void
    ) {
        self.device = device
        self.found = found
        super.init()
        failures = NotificationCenter.default.addObserver(
            forName: AVCaptureSession.runtimeErrorNotification, object: session, queue: .main
        ) { _ in MainActor.assumeIsolated(failed) }
    }

    deinit { failures.map(NotificationCenter.default.removeObserver) }

    func start() async -> Bool {
        await withCheckedContinuation { answer in
            queue.async {
                let isReady = self.connect()
                if isReady { self.session.startRunning() }
                answer.resume(returning: isReady && self.session.isRunning)
            }
        }
    }

    func stop() { queue.async { self.session.stopRunning() } }

    private func connect() -> Bool {
        let output = Self.reader
        guard let input = try? AVCaptureDeviceInput(device: device), session.canAddInput(input),
            session.canAddOutput(output)
        else { return false }
        session.beginConfiguration()
        defer { session.commitConfiguration() }
        session.addInput(input)
        session.addOutput(output)
        // A full folder's code has 177 squares on a side.
        if session.canSetSessionPreset(.hd1920x1080) { session.sessionPreset = .hd1920x1080 }
        #if os(iOS)
        // Beside another app on an iPad.
        if session.isMultitaskingCameraAccessSupported { session.isMultitaskingCameraAccessEnabled = true }
        #endif
        return read(from: output)
    }

    /// The camera sees the same code many times a second.
    private func hear(_ text: String?) {
        guard let text, text != last else { return }
        last = text
        let found = found
        Task { @MainActor in found(text) }
    }
}

// **The two systems find a code in different places.** iOS reads it in the capture. A Mac's capture has no
// promise of that for every camera, so there each picture goes through Vision.
#if os(macOS)
extension CameraFeed: AVCaptureVideoDataOutputSampleBufferDelegate {
    private static var reader: AVCaptureVideoDataOutput { AVCaptureVideoDataOutput() }

    private func read(from output: AVCaptureVideoDataOutput) -> Bool {
        output.alwaysDiscardsLateVideoFrames = true
        output.setSampleBufferDelegate(self, queue: queue)
        return true
    }

    func captureOutput(
        _ output: AVCaptureOutput, didOutput buffer: CMSampleBuffer, from connection: AVCaptureConnection
    ) {
        guard let picture = CMSampleBufferGetImageBuffer(buffer) else { return }
        hear(CodeReader.text(in: VNImageRequestHandler(cvPixelBuffer: picture)))
    }
}

/// Finds a QR code in one picture of a camera.
enum CodeReader {
    static func text(in picture: VNImageRequestHandler) -> String? {
        let request = VNDetectBarcodesRequest()
        request.symbologies = [.qr]
        try? picture.perform([request])
        return request.results?.lazy.compactMap(\.payloadStringValue).first
    }
}
#else
extension CameraFeed: AVCaptureMetadataOutputObjectsDelegate {
    private static var reader: AVCaptureMetadataOutput { AVCaptureMetadataOutput() }

    private func read(from output: AVCaptureMetadataOutput) -> Bool {
        guard output.availableMetadataObjectTypes.contains(.qr) else { return false }
        output.metadataObjectTypes = [.qr]
        output.setMetadataObjectsDelegate(self, queue: queue)
        return true
    }

    func metadataOutput(
        _ output: AVCaptureMetadataOutput, didOutput objects: [AVMetadataObject], from connection: AVCaptureConnection
    ) {
        hear(objects.lazy.compactMap { ($0 as? AVMetadataMachineReadableCodeObject)?.stringValue }.first)
    }
}
#endif

/// Keeps the picture upright while the device turns.
@MainActor private final class CameraHorizon {
    let layer: AVCaptureVideoPreviewLayer
    private let coordinator: AVCaptureDevice.RotationCoordinator
    private var turning: NSKeyValueObservation?

    init(feed: CameraFeed) {
        layer = AVCaptureVideoPreviewLayer(session: feed.session)
        layer.videoGravity = .resizeAspectFill
        coordinator = .init(device: feed.device, previewLayer: layer)
        turn()
        turning = coordinator.observe(\.videoRotationAngleForHorizonLevelPreview) { [weak self] _, _ in
            // The system changes it on the main thread.
            MainActor.assumeIsolated { self?.turn() }
        }
    }

    private func turn() {
        let angle = coordinator.videoRotationAngleForHorizonLevelPreview
        if let connection = layer.connection, connection.isVideoRotationAngleSupported(angle) {
            connection.videoRotationAngle = angle
        }
    }
}

// SwiftUI has no view for the camera's picture, so this is the one place in `Shared` with a view of each
// system.
#if os(macOS)
private struct CameraPicture: NSViewRepresentable {
    let feed: CameraFeed

    func makeCoordinator() -> CameraHorizon { CameraHorizon(feed: feed) }

    func makeNSView(context: Context) -> NSView {
        let view = NSView()
        view.layer = context.coordinator.layer
        view.wantsLayer = true
        return view
    }

    func updateNSView(_ view: NSView, context: Context) {}
}
#else
private struct CameraPicture: UIViewRepresentable {
    let feed: CameraFeed

    func makeCoordinator() -> CameraHorizon { CameraHorizon(feed: feed) }

    func makeUIView(context: Context) -> LayerView {
        let view = LayerView()
        view.content = context.coordinator.layer
        view.layer.addSublayer(context.coordinator.layer)
        return view
    }

    func updateUIView(_ view: LayerView, context: Context) {}

    final class LayerView: UIView {
        var content: CALayer?

        override func layoutSubviews() {
            super.layoutSubviews()
            CATransaction.begin()
            CATransaction.setDisableActions(true)
            content?.frame = bounds
            CATransaction.commit()
        }
    }
}
#endif

/// The camera's picture, or why there is none.
struct CameraPanel: View {
    struct Labels {
        let starting: String
        let refused: String
        let missing: String
        let failed: String
        let openSettings: String
    }

    let state: CodeCamera.State
    let labels: Labels
    let picture: AnyView
    let openSettings: () -> Void

    var body: some View {
        switch state {
        case .starting:
            LoadingState(message: labels.starting)
        case .running:
            picture
                .aspectRatio(1, contentMode: .fit)
                .background(.black)
                .clipShape(.rect(cornerRadius: 16))
                .frame(maxWidth: 420)
                .frame(maxWidth: .infinity)
                .accessibilityHidden(true)
        case .refused:
            EmptyState(
                icon: .close, message: labels.refused,
                offer: .init(title: labels.openSettings, perform: openSettings))
        case .missing:
            EmptyState(icon: .close, message: labels.missing)
        case .failed:
            EmptyState(icon: .close, message: labels.failed)
        }
    }
}

#if DEBUG
struct CameraSamples: View {
    var body: some View {
        VStack(spacing: 8) {
            ForEach(CodeCamera.State.allCases, id: \.self) { state in
                CameraPanel(
                    state: state,
                    labels: .init(
                        starting: "Starting the camera…",
                        refused: "The camera was not allowed. Turn it on for this app in the system settings, or use “Can't scan it?” below.",
                        missing: "Nenhuma câmera foi encontrada. Use “Não consegue ler?” abaixo.",
                        failed: "The camera could not be started. Use “Can't scan it?” below.",
                        openSettings: "Open Settings"),
                    picture: AnyView(QRCard(code: .sample("KM Native"), label: "").padding(40)),
                    openSettings: {})
                RowLine()
            }
        }
    }
}

#Preview("Light") { CameraSamples().sample(.light) }
#Preview("Dark") { CameraSamples().sample(.dark) }
#Preview("Largest text") { CameraSamples().sample(.largest) }
#endif
