//
//  HomeSearchResultsView.swift
//  MVP1
//
//  Created by Brian Tiger Chow on 5/5/21.
//

import SwiftUI
import KitchenCommon

struct HomeSearchResultsView: View {

    @EnvironmentObject var store: Store

    @Binding var query: String

    var ingredientSelected: ((Ingredient) -> Void)?

    var body: some View {
        List(
            store.search(query),
            id: \.self
        ) { g in
            HStack {
                Text(g.titleNormalized)
                Spacer()
            }
            .contentShape(Rectangle()) // so entire bar is tappable
            .onTapGesture {
                ingredientSelected?(g)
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
    static var previews: some View {
        HomeSearchResultsView(query: .constant("bee"))
            .environmentObject(try! Store())
    }
}
