//
//  ContentView.swift
//  Shared
//
//  Created by Brian Tiger Chow on 3/3/21.
//



// construct a list so that when state changes
// the value is read
// and store.findIngredients is called
// returning a list
// which is made into a List view
// no need to make the result also a SwiftUI binding/state/whatever
// ok. let's proceed.
// make a List
// populate with fake data
// then wire up
// store.search(query)
// NB: it must be placed in some execution context
// by execution context i mean


import SwiftUI
import KitchenCommon

struct ContentView: View {
    
    var body: some View {
        SearchView()
    }
}



struct ContentView_Previews: PreviewProvider {
    static var previews: some View {
        ContentView()
    }
}
