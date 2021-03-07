//
//  DetailsSheet.swift
//  multiplat
//
//  Created by Brian Tiger Chow on 3/6/21.
//

import SwiftUI
import KitchenCommon

struct DetailsSheet: View {
    let ingredient: Ingredient
    var body: some View {
        HStack {
            VStack(alignment: .trailing) {
                Text(ingredient.titleNormalized)
                    .font(.largeTitle)
                    .bold()
                Spacer()
            }
            Spacer()
        }
        .padding()
    }
}

struct DetailsSheet_Previews: PreviewProvider {
    static var previews: some View {
        DetailsSheet(ingredient: ing("Rice"))
    }
}
