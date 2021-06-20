//
//  IngredientListDetailView.swift
//  multiplat
//
//  Created by Brian Tiger Chow on 4/28/21.
//

import KitchenCommon
import SwiftUI

struct IngredientListDetailView: View {

    @EnvironmentObject private var store: Store

    @State var ingredients: [Ingredient] = []

    var url: URL {
        let params = ingredients
            .map { $0.titleNormalized }
            .map { $0.replacingOccurrences(of: " ", with: "+") }
            .joined(separator: "+")
            .appending("+recipe")
        let s = "https://google.com/search?q=\(params)"
        return URL(string: s)!
    }

    var body: some View {
        VStack {
            Form {
                Section(header: "\(ingredients.count) ingredients") {
                    ForEach(ingredients, id: \.id) { g in
                        HStack {
                            Text(g.titleNormalized)
                            Spacer()
                        }
                    }
                }
                Section {
                    HStack {
                        Image(systemName: .safari)
                            .foregroundColor(.systemBlue)
                        Link("Find Recipes Online", destination: url)
                    }
                }
            }
            .listStyle(GroupedListStyle())
        }
    }
}

struct IngredientListDetailView_Previews: PreviewProvider {
    static let ings = [
        ing("apples"),
        ing("bananas")
    ]
    static var previews: some View {
        IngredientListDetailView(ingredients: ings)
    }
}
