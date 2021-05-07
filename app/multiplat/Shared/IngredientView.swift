//
//  IngredientView.swift
//  MVP1
//
//  Created by Brian Tiger Chow on 5/7/21.
//

import SwiftUI
import KitchenCommon

struct IngredientView: View {

    let ingredient: Ingredient


    var body: some View {
        VStack {
            Form {
                Section(header: Text("")) {
                    FactView(key: "Season", value: "Autumn/Winter")
                    FactView(key: "Spice Timing", value: "Late")

                }
                Section(header: Text("pairings")) {
                    // TODO get pairings from the store
                    Text("basil")
                    Text("dill")
                    Text("mint")
                    Text("rosemary")
                }
            }
            .listStyle(GroupedListStyle())
        }
        .navigationTitle(
            ingredient.titleNormalized.uppercased()
        )
    }
}

fileprivate struct FactView: View {
    let key: String
    let value: String
    var body: some View {
        HStack {
            Text(key)
                .bold()
            Spacer()
            Text(value)
                .alignmentGuide(.trailing)
        }
    }
}
struct IngredientView_Previews: PreviewProvider {
    static let g = ing("Foo")
    static var previews: some View {
        NavigationView {
            IngredientView(ingredient: Self.g)
        }
    }
}
