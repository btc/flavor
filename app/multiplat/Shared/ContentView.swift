//
//  ContentView.swift
//  Shared
//
//  Created by Brian Tiger Chow on 3/3/21.
//



// construct a list so that when state changes
// the value is read
// and store.findIngredients is called
// returning a list
// which is made into a List view
// no need to make the result also a SwiftUI binding/state/whatever
// ok. let's proceed.
// make a List
// populate with fake data
// then wire up
// store.search(query)
// NB: it must be placed in some execution context
// by execution context i mean


import SwiftUI
import KitchenCommon

struct ContentView: View {
    // TODO double tap search to focus the field
    @State private var selected = 1

    var body: some View {
        TabView(selection: $selected) {
            HomeView()
                .tabItem {
                    if selected == 1 {
                        Image(systemName: "magnifyingglass.circle.fill")
                    } else {
                        Image(systemName: "magnifyingglass.circle")
                    }
                    Text("Home")
                }
                .tag(1)
            SearchView()
                .tabItem {
                    if selected == 0 {
                        Image(systemName: "magnifyingglass.circle.fill")
                    } else {
                        Image(systemName: "magnifyingglass.circle")
                    }
                    Text("Combinations")
                }
                .tag(0)
            SavedView()
                .tabItem {
                    if selected == 2 {
                        Image(systemName: "bookmark.fill")
                    } else {
                        Image(systemName: "bookmark")
                    }
                    Text("Saved")
                }
                .tag(2)
        }
    }
}

struct ContentView_Previews: PreviewProvider {

    static var store = try! Store()

    static var previews: some View {
        ContentView()
            .environmentObject(store)
    }
}
