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

    // the main data store
    @EnvironmentObject var store: Store

    // the user's current search query
    @State private var query = ""

    // determines whether to show false: results <or> true: completions
    @State var isEditing = false

    var body: some View {
        navAttempt
    }

    var navAttempt: some View {
        NavigationView {
            ScrollView {
                LazyVStack(spacing: 0, pinnedViews: [.sectionHeaders]) {
                    Section(header: searchBar) {
                        title("A-Z")
                            .padding(.top, 40)
                        ingredientForEach
                            .padding(.regular)
                    }
                }
                .navigationBarTitle("Search", displayMode: .automatic)
            }
        }
    }

    var geoAttempt: some View {
        GeometryReader { g in
            ScrollView {
                title("Search")
                searchBar
                title("A-Z")
                ingredientList
                    .frame(width: g.size.width - 5,
                           height: g.size.height - 50,
                           alignment: .center)
                Spacer()
            }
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
        SearchBar("Search...", text: $query, isEditing: $isEditing)
            .showsCancelButton(isEditing)
    }

    func title(_ text: String) -> some View {
        HStack(alignment: .top) {
            Text(text)
                .font(.largeTitle)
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
