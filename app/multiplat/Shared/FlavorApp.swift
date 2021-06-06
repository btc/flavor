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
