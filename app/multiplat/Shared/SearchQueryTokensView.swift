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
                        .font(.body)
                        .padding(.vertical, 3)
                        .padding(.horizontal, 12.0)
                        .background(Color(UIColor.systemBlue))
                        .cornerRadius(12)
                        .foregroundColor(.white)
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
