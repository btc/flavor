//
//  SearchQueryTokensView.swift
//  multiplat
//
//  Created by Brian Tiger Chow on 3/6/21.
//

import SwiftUI
import KitchenCommon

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
                    Text(g.titleNormalized)
                        .foregroundColor(.white)
                        .padding()
                        .background(Color.blue)
                        .clipShape(RoundedRectangle())
                    // TODO add margin
                    // TODO add x text to the right of the token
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
