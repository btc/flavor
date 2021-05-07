//
//  IngredientView.swift
//  MVP1
//
//  Created by Brian Tiger Chow on 5/7/21.
//

import SwiftUI

struct IngredientView: View {
    var body: some View {
        VStack {
            Form {
                Section(header: Text("")) {
                    FactView(key: "Season", value: "Autumn/Winter")
                    FactView(key: "Spice Timing", value: "Late")

                }
                Section(header: Text("pairings")) {
                    Text("basil")
                    Text("dill")
                    Text("mint")
                    Text("rosemary")
                }
            }
            .listStyle(GroupedListStyle())
        }
        .navigationTitle("Cocoa Powder")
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
    static var previews: some View {
        NavigationView {
            IngredientView()
        }
    }
}
