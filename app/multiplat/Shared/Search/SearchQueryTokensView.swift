//
//  SearchQueryTokensView.swift
//  multiplat
//
//  Created by Brian Tiger Chow on 3/6/21.
//

import SwiftUI
import KitchenCommon

// TODO long-press to open sheet
// TODO split to multiple rows if overflow
// https://fivestars.blog/swiftui/flexible-swiftui.html
// https://www.codingwithjeff.org/blog/flowing-grid-layout-swiftui/

struct SearchQueryTokensView: View {
    @Binding var tokens: [Ingredient]

    var body: some View {
        HStack {
            ForEach(tokens, id: \.id) { g in
                Button(action: {
                    withAnimation {
                        tokens.removeAll {
                            $0.id == g.id
                        }
                    }
                }, label: {
                    #if os(macOS)
                    Text(g.titleNormalized)
                    #else
                    Text(g.titleNormalized)
                        .padding(.vertical, 3)
                        .padding(.horizontal, 12.0)
                        .background(Color(.systemBlue))
                        .cornerRadius(12)
                        .foregroundColor(.white)
                    #endif
                })
            }
        }
    }
}

struct SearchQueryTokensView_Previews: PreviewProvider {
    static var previews: some View {
        SearchQueryTokensView(tokens: .constant(testIngredients()))
    }
}
