//
//  multiplatApp.swift
//  Shared
//
//  Created by Brian Tiger Chow on 3/3/21.
//

// TODO https://github.com/LowKostKustomz/StatusAlert

import UIKit
import SwiftUI
import KitchenCommon
import URLImageStore
import URLImage
import Toast

@main
struct FlavorApp: App {
    @StateObject private var store = try! Store()
    
    let urlImageService = URLImageService(fileStore: URLImageFileStore(),
                                          inMemoryStore: URLImageInMemoryStore())
    
    var body: some Scene {
        WindowGroup {
            TabbedContentView()
                .environmentObject(store)
                .environment(\.urlImageService, urlImageService)
                .onAppear {
                    setupChatBubble()
                }
        }
    }

    private func setupChatBubble() {
        guard let windowScene = UIApplication.shared.connectedScenes
            .compactMap({ $0 as? UIWindowScene })
            .first else { return }

        let bubble = ChatBubbleWindow(windowScene: windowScene)
        ChatBubbleManager.shared.bubble = bubble

        bubble.onTap = {
            guard ClaudeAPIService.hasAPIKey() else {
                bubble.hideBubble()
                if let topVC = windowScene.windows
                    .first(where: \.isKeyWindow)?
                    .rootViewController?
                    .presentedViewController ?? windowScene.windows
                    .first(where: \.isKeyWindow)?
                    .rootViewController {
                    let alert = UIAlertController(
                        title: "API Key Required",
                        message: "Set up your Claude API key in Settings to start chatting.",
                        preferredStyle: .alert
                    )
                    alert.addAction(UIAlertAction(title: "Open Settings", style: .default) { _ in
                        bubble.showBubble()
                        if let tabVC = windowScene.windows
                            .first(where: \.isKeyWindow)?
                            .rootViewController as? UITabBarController ??
                            (windowScene.windows.first(where: \.isKeyWindow)?
                                .rootViewController?.children.first as? UITabBarController) {
                            tabVC.selectedIndex = 1
                            if let nav = tabVC.selectedViewController as? UINavigationController {
                                nav.pushViewController(SettingsViewController(), animated: true)
                            }
                        }
                    })
                    alert.addAction(UIAlertAction(title: "Cancel", style: .cancel) { _ in
                        bubble.showBubble()
                    })
                    topVC.present(alert, animated: true)
                }
                return
            }

            let context = ChatContextStore.shared.activeContext
            bubble.hideBubble()

            let chatVC = ChatViewController(context: context) {
                bubble.showBubble()
            }

            if let topVC = windowScene.windows
                .first(where: \.isKeyWindow)?
                .rootViewController {
                var presenter = topVC
                while let presented = presenter.presentedViewController {
                    presenter = presented
                }
                presenter.present(chatVC, animated: true)
            }
        }
    }
}

class ChatBubbleManager {
    static let shared = ChatBubbleManager()
    var bubble: ChatBubbleWindow?
}

extension UIViewController {
    func pushViewController(_ vc: UIViewController, withBackButtonTitle t: String? = nil) {
        navigationItem.backButtonTitle = t ?? "Search"
        navigationController?.pushViewController(vc, animated: true)
    }
    
    func toast(_ message: String) {
        hideAllAllToasts()
        var style = ToastStyle()
        style.backgroundColor = .systemGray
        navigationController?.view.makeToast(message, duration: 1.5, position: .top, style: style)
    }
    
    func hideAllAllToasts() {
        navigationController?.view.hideAllToasts()
    }
}
