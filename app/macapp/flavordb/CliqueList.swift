//
//  CliqueList.swift
//  flavordb
//
//  Created by Brian Tiger Chow on 12/30/20.
//  Copyright © 2020 spanda. All rights reserved.
//

import KitchenCommon
import SwiftUI

public struct CliqueList: View {

    @State var results: [[String]]

    public var body: some View {
        List(self.results, id: \.self) { r in
            ForEach(r.indices, id: \.self) { i in
                if i != 0 { // between elements
                    Text("+")
                }
                Button(action: { print("clicked \(r[i])!")}, label: {
                    Text(r[i])
                })
            }
        }
    }
}

struct CliqueList_Previews: PreviewProvider {

    static let store = MemStore()

    static var results = [
        ["apples", "kale"],
        ["kale", "broccoli"],
    ]

    static var previews: some View {
        CliqueList(results: results)
    }
}

// TODO: hide scroll indicators in list https://stackoverflow.com/questions/58320037/is-there-a-way-to-hide-scroll-indicators-in-a-swiftui-list
