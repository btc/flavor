//
//  MultiSearchView.swift
//  MVP1 (iOS)
//
//  Created by Brian Tiger Chow on 5/12/21.
//

import SwiftUI
import KitchenCommon

// TODO use UIHostingController for HomeSearchResultsView
// TODO navigationController?.pushViewController(vc, animated: true)
// TODO context for datasources etc
// TODO environment for SwiftUI for color scheme etc
// TODO transaction for animation in SwiftUI
// TODO composing views https://www.hackingwithswift.com/articles/89/how-to-move-view-code-out-of-your-view-controllers
// see search scope scroll tweaking: https://github.com/powerje/SearchController
// TODO user can swipe right toggle in inventory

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
