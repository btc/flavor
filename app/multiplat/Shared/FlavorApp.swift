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
            MultiSearchView()
                .environmentObject(store)
                .environment(\.urlImageService, urlImageService)
        }
    }
}

extension UIView {
    func pushViewController(_ vc: UIViewController, withBackButtonTitle t: String? = nil) {
        nearestNavigationController?
            .navigationItem.backButtonTitle = t ?? "Search"
        nearestNavigationController?.pushViewController(vc, animated: true)
    }
    
    func toast(_ message: String) {
        hideAllAllToasts()
        var style = ToastStyle()
        style.backgroundColor = .systemGray
        nearestNavigationController?.view.makeToast(message, duration: 1.5, position: .top, style: style)
    }
    
    func hideAllAllToasts() {
        nearestNavigationController?.view.hideAllToasts()
    }
}
