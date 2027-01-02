import SwiftUI
import UIKit

@main
struct KaraokeRemoteNativeApp: App {
    @State private var store = RemoteStore.launched()

    #if DEBUG
    init() {
        GalleryPictures.runIfAsked()
        Look.apply()
    }
    #else
    init() { Look.apply() }
    #endif

    var body: some Scene {
        WindowGroup {
            #if DEBUG
            Group {
                if Launch.isUnitTest {
                    // The tests make stores of their own, and this one would look for a machine.
                    Color.clear
                } else if let page = Launch.galleryPage {
                    if let page = GalleryPage(rawValue: page) { GalleryPageView(page: page) } else { Gallery() }
                } else if let stage = Launch.stage {
                    StageView(stage: stage)
                } else {
                    app
                }
            }
            .preferredColorScheme(Launch.isDark ? .dark : nil)
            #else
            app
            #endif
        }
    }

    private var app: some View {
        RootView(store: store) { Task { await store.launch() } }.task { await store.launch() }
    }
}

/// What SwiftUI has no word for.
@MainActor private enum Look {
    static func apply() {
        // The queue's length is not the system's red, which here means that something is wrong. The bar at
        // the top of an iPad stays red, because it follows no appearance.
        let bar = UITabBarAppearance()
        bar.configureWithDefaultBackground()
        for layout in [
            bar.stackedLayoutAppearance, bar.inlineLayoutAppearance, bar.compactInlineLayoutAppearance,
        ] {
            for state in [layout.normal, layout.selected] {
                state.badgeBackgroundColor = UIColor(resource: .action)
                state.badgeTextAttributes = [.foregroundColor: UIColor(resource: .onAction)]
            }
        }
        UITabBar.appearance().standardAppearance = bar
    }
}
