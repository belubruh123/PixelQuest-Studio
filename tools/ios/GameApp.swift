import SwiftUI
import UIKit
import WebKit

/// The iPhone and iPad app around a game: the page of the website export in full screen.
@main
struct GameApp: App {
    var body: some Scene {
        WindowGroup {
            GamePage()
                .ignoresSafeArea()
                .statusBarHidden(true)
                .persistentSystemOverlays(.hidden)
                .background(Color.black)
                .onAppear { UIApplication.shared.isIdleTimerDisabled = true }
        }
    }
}

struct GamePage: UIViewRepresentable {
    func makeUIView(context: Context) -> WKWebView {
        let setup = WKWebViewConfiguration()
        setup.allowsInlineMediaPlayback = true
        setup.mediaTypesRequiringUserActionForPlayback = []
        let web = WKWebView(frame: .zero, configuration: setup)
        web.isOpaque = false
        web.backgroundColor = .black
        web.scrollView.isScrollEnabled = false
        web.scrollView.contentInsetAdjustmentBehavior = .never
        if let page = Bundle.main.url(forResource: "index", withExtension: "html") {
            web.loadFileURL(page, allowingReadAccessTo: page.deletingLastPathComponent())
        }
        return web
    }

    func updateUIView(_ view: WKWebView, context: Context) {}
}
