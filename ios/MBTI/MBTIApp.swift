import UIKit
import SwiftUI

@main
struct MBTIApp: App {
    var body: some Scene {
        WindowGroup {
            WebShellView()
                .ignoresSafeArea()
        }
    }
}

private struct WebShellView: UIViewControllerRepresentable {
    func makeUIViewController(context: Context) -> WebShellViewController {
        WebShellViewController()
    }

    func updateUIViewController(_ uiViewController: WebShellViewController, context: Context) {}
}
