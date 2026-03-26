//
//  HomeSearchResultsView.swift
//  MVP1
//
//  Created by Brian Tiger Chow on 5/5/21.
//

import SwiftUI
import KitchenCommon

struct HomeSearchResultsView: View {

    public class Query: ObservableObject {
        @Published var text: String = ""
    }

    @EnvironmentObject var store: Store
    @ObservedObject var query: Query
    @State private var completions: [Ingredient] = []

    var ingredientSelected: ((Ingredient) -> Void)?

    var body: some View {
        List(
            completions,
            id: \.self
        ) { g in
            HStack {
                Text(g.titleNormalized.uppercased())
                Spacer()
            }
            .contentShape(Rectangle()) // so entire bar is tappable
            .onTapGesture {
                ingredientSelected?(g)
            }
        }
        .onChange(of: query.text) { _, text in
            DispatchQueue.global(qos: .userInteractive).async {
                let curr = store.search(text)
                DispatchQueue.main.async {
                    if curr.isEmpty {
                        return
                    }
                    withAnimation {
                        completions = curr
                    }
                }
            }
        }
    }

    func onIngredientSelected(perform action: @escaping (Ingredient) -> Void) -> Self {
         var copy = self
         copy.ingredientSelected = action
         return copy
     }
}

struct HomeSearchResultsView_Previews: PreviewProvider {
    static var query = HomeSearchResultsView.Query()
    static var previews: some View {
        HomeSearchResultsView(query: query)
            .environmentObject(try! Store())
    }
}
