//
//  ContentView.swift
//  flavordb
//
//  Created by Brian Tiger Chow on 5/5/20.
//  Copyright © 2020 spanda. All rights reserved.
//

import SwiftUI

struct ContentView: View {
    @State private var starred : Bool = false
    @State private var commits : Bool = false
    
    var body: some View {
        GeometryReader { g in
            HSplitView {
                
                VStack { // inventory, etc.
                    
                    // specific combinations
                    // which can be saved as commits
                    // or can be viewed
                    // in combinations view
                    Text("Staged")
                        .frame(maxWidth: .infinity, maxHeight: .infinity)
                    // the default data for combinations,
                    // indicative of whats in stock
                    Text("Inventory")
                        .frame(maxWidth: .infinity, maxHeight: .infinity)
                    // saved, of interest, but not used for anything
                    if self.starred {
                        Text("Starred")
                            .frame(maxWidth: .infinity, maxHeight: .infinity)
                        
                    }
                    if self.commits {
                        
                        // saved combinations
                        Text("Commits")
                            .frame(maxWidth: .infinity, maxHeight: .infinity)
                        
                    }
                    HStack {
                        Toggle(isOn: self.$starred) {
                            Text("starred")
                        }
                        Toggle(isOn: self.$commits) {
                            Text("commits")
                        }
                    }.padding().frame(maxHeight: TextyHeightDefault)
                }
                .border(Color.green, width: 2)
                .frame(idealWidth: g.size.width / 4)
                
                TabView {
                    VStack {
                        
                        Text("Search field")
                            .frame(maxWidth: .infinity, maxHeight: TextyHeightDefault).border(Color.yellow, width: 2)
                        Text("Results")
                            .frame(maxWidth: .infinity, maxHeight: .infinity)
                    }
                    .border(Color.orange, width: 2)
                    .tabItem {
                        Text("Ingredient Search")
                    }
                    
                    VStack {
                        Text("chive")
                        
                    }
                    .tabItem {
                        Text("Combinations")
                    }
                }
                .frame(idealWidth: g.size.width * 3 / 4)
                
                VStack {
                    
             
                    Text("Detail View")
                        .frame(maxWidth: .infinity, maxHeight: .infinity)
                    
                }
                .border(Color.green, width: 2)
                .frame(idealWidth: g.size.width / 4)
            }
        }
    }
}


struct ContentView_Previews: PreviewProvider {
    static var previews: some View {
        ContentView()
    }
}
