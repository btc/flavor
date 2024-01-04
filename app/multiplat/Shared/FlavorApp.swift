//
//  multiplatApp.swift
//  Shared
//
//  Created by Brian Tiger Chow on 3/3/21.
//

// TODO https://github.com/LowKostKustomz/StatusAlert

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
        }
    }
}

extension UIViewController {
    func pushViewController(_ vc: UIViewController, withBackButtonTitle t: String? = nil) {
        navigationItem.backButtonTitle = t ?? "My Stuff"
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
