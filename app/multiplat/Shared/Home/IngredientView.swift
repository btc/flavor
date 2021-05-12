//
//  IngredientView.swift
//  MVP1
//
//  Created by Brian Tiger Chow on 5/7/21.
//

import SwiftUI
import KitchenCommon

struct IngredientView: View {

    @EnvironmentObject var store: Store

    let ingredient: Ingredient

    var body: some View {
        VStack {
            Form {
                Section(header: Text("")) {
                    FactView(key: "Season", value: "Autumn/Winter")
                    FactView(key: "Spice Timing", value: "Late")

                }
                
                let pairings = store.matrix.pairings(ingredient.id)

                Section(header: Text("\(pairings.count) pairings")) {
                    ForEach(pairings, id: \.self) { gid in
                        Text(store.matrix.normalizedTitle(of: gid))
                    }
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
