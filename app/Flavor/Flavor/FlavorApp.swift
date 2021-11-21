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

    var body: some Scene {
        WindowGroup {
        Container()
            .edgesIgnoringSafeArea(.all)
            .background(.white)
        }
    }
}

fileprivate struct Container: UIViewControllerRepresentable {
    typealias UIViewControllerType = UIViewController
    func makeUIViewController(context: Context) ->  UIViewController {
        DI.container.resolve(TabBarController.self)!
    }
    func updateUIViewController(_ uiViewController:  UIViewController, context: Context) { }
}

class AppDelegate: NSObject, UIApplicationDelegate
{
    func application(_ application: UIApplication, didFinishLaunchingWithOptions launchOptions: [UIApplication.LaunchOptionsKey : Any]? = nil) -> Bool
    {
        return true
    }
}
