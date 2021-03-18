//
//  ContentView.swift
//  testing movement
//
//  Created by Brian Tiger Chow on 3/18/21.
//

import SwiftUI

struct ContentView: View {

    @Namespace private var searchViews
    @Namespace private var ingredientTitleText

    @State var showResults: Bool = false
    let searchViewId = "searchViewId"


    var body: some View {
        VStack(alignment: .leading) {
            Toggle("Show Results",
                   isOn: $showResults
                    .animation()
            )
            Spacer()
            if showResults {
                Text("s")
                    .matchedGeometryEffect(id: searchViewId, in: searchViews)
                List {
                    Text("corn")
                    Text("ginger")
                }
            } else {
                Text("s")
                    .matchedGeometryEffect(id: searchViewId, in: searchViews, isSource: true)
                Spacer()
            }
        }
        .padding()
    }
}

struct ContentView_Previews: PreviewProvider {
    static var previews: some View {
        ContentView(showResults: false)
        ContentView(showResults: true)
    }
}
