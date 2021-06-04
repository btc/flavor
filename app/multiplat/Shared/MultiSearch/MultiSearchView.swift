//
//  MultiSearchView.swift
//  MVP1 (iOS)
//
//  Created by Brian Tiger Chow on 5/12/21.
//

import SwiftUI
import KitchenCommon

struct MultiSearchView: View {
    var body: some View {
        Container()
            .edgesIgnoringSafeArea(.all)
            .background(.white)

    }
}

fileprivate struct Container: UIViewControllerRepresentable {

    @EnvironmentObject private var store: Store

    typealias UIViewControllerType = UIViewController

    private func makeNav() -> UINavigationController {
        UINavigationController(rootViewController: MultiSearchViewController(store: store))
    }

    func makeUIViewController(context: Context) ->  UIViewController {
        makeNav()
    }

    func updateUIViewController(_ uiViewController:  UIViewController, context: Context) {
        // TODO anything needed here?
    }
}


struct MultiSearchView_Previews: PreviewProvider {
    static var previews: some View {
        MultiSearchView()
            .environmentObject(try! Store())
    }
}
