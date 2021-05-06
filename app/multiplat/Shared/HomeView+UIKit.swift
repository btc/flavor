//
//  HomeView+UIKit.swift
//  MVP1
//
//  Created by Brian Tiger Chow on 5/6/21.
//

import SwiftUI
import KitchenCommon

// TODO use UIHostingController for the search results view

struct HomeView_UIKit: View {

    // the main data store
    @EnvironmentObject var store: Store

    var body: some View {
        Text("Hello, World!")
    }
}

struct HomeView_UIKit_Previews: PreviewProvider {
    static var previews: some View {
        HomeView_UIKit()
            .environmentObject(try! Store())
    }
}
