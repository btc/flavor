//
//  HomeView.swift
//  MVP1
//
//  Created by Brian Tiger Chow on 5/1/21.
//

import SwiftUI
import KitchenCommon
import SwiftUIX

struct HomeView: View {

    // TODO: follow this guide to embed the search bar
    // inside the nav heading
    // http://blog.eppz.eu/swiftui-search-bar-in-the-navigation-bar/
    // https://github.com/Geri-Borbas/iOS.Blog.SwiftUI_Search_Bar_in_Navigation_Bar

    // the main data store
    @EnvironmentObject var store: Store

    // the user's current search query
    @State private var query = ""

    // determines whether to show false: results <or> true: completions
    @State var isEditing = false

    var body: some View {
        NavigationView {
            ScrollView {
                LazyVStack(spacing: 0, pinnedViews: [.sectionHeaders]) {
                    Section(header: searchBar) {
                        title("All Ingredients")
                            .padding(.top, 40)
                        ingredientForEach
                            .padding(.regular)
                    }
                }
            }
            .navigationBarTitle("Search", displayMode: .automatic)
        }
    }

    var ingredientList: some View {
        List {
            ForEach(store.ingredients, id: \.id) { g in
                HStack {
                    Text(g.titleNormalized)
                    Spacer()
                }
                //.contentShape(Rectangle())
            }
        }
    }


    var ingredientForEach: some View {
        ForEach(store.ingredients, id: \.id) { g in
            HStack {
                Text(g.titleNormalized)
                Spacer()
            }
            //.contentShape(Rectangle())
        }
    }

    var searchBar: some View {
        SearchBar("Veggies, Fruits, Spices, and More", text: $query, isEditing: $isEditing)
            .showsCancelButton(isEditing)
            .background(.systemBackground)

        // TODO: make the background translucent to match the bar

        // TODO: change the color to match the bar

        // TODO: display a separator with Color `.separator`
        // which is invisible normally, but visible when pinned
        // to the bar
    }

    func title(_ text: String) -> some View {
        HStack(alignment: .top) {
            Text(text)
                .font(.title)
                .bold()
            Spacer()
        }
        .padding(.leading, 10) // TODO default?
    }
}

struct HomeView_Previews: PreviewProvider {
    static var previews: some View {
        HomeView()
            .environmentObject(try! Store())
    }
}
