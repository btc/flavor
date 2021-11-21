//
//  FlavorApp.swift
//  Flavor
//
//  Created by Brian Tiger Chow on 11/19/21.
//

import SwiftUI
import Swinject
import KitchenCommon

@main
struct FlavorApp: App {

    @UIApplicationDelegateAdaptor(AppDelegate.self) var appDelegate

    let container: Container = {
        let container = Container()
        container.register(Store.self) { _ in try! Store() }
        return container
    }()

    init() {
    }

    var body: some Scene {
        WindowGroup {
            ContentView()
        }
    }
}

class AppDelegate: NSObject, UIApplicationDelegate
{
    func application(_ application: UIApplication, didFinishLaunchingWithOptions launchOptions: [UIApplication.LaunchOptionsKey : Any]? = nil) -> Bool
    {
        return true
    }
}
