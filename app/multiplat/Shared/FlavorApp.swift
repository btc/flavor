//
//  multiplatApp.swift
//  Shared
//
//  Created by Brian Tiger Chow on 3/3/21.
//

// TODO inventory use archivebox symbol

import SwiftUI
import KitchenCommon

@main
struct FlavorApp: App {
    @StateObject private var store = try! Store()
    
    var body: some Scene {
        WindowGroup {
            MultiSearchView()
                .environmentObject(store)
        }
    }
}
