import SwiftUI

@main
struct KaraokeRemoteNativeApp: App {
    #if DEBUG
    init() { GalleryPictures.runIfAsked() }
    #endif

    var body: some Scene {
        WindowGroup {
            #if DEBUG
            // `-gallery player` opens one page, which is how the audit reaches each of them.
            if let page = UserDefaults.standard.string(forKey: "gallery").flatMap(GalleryPage.init) {
                GalleryPageView(page: page)
            } else {
                Gallery()
            }
            #else
            // The screens go here with the Rust core. Until then only a debug build shows something.
            Color(.screen).ignoresSafeArea()
            #endif
        }
    }
}
