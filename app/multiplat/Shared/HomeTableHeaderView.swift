//
//  HomeTableHeaderView.swift
//  MVP1
//
//  Created by Brian Tiger Chow on 5/9/21.
//

import SwiftUI

// TODO: check out https://www.appcoda.com/learnswiftui/swiftui-gridlayout.html

struct HomeTableHeaderView: View {
    var items: [GridItem] = Array(repeating: .init(.flexible()), count: 2)

    let spacing: CGFloat = 20.0

    var body: some View {
        GeometryReader { proxy in
            VStack {
                LazyVGrid(columns: items, spacing: spacing) {
                    ForEach(0..<4) { index in
                        RoundedRectangle(cornerRadius: 10)
                            .foregroundColor(.blue)
                            .frame(width: proxy.size.width / 2 - spacing / 2,
                                   height: 100)
                    }
                }
            }
        }
    }
}

struct HomeTableHeaderView_Previews: PreviewProvider {
    static var previews: some View {
        HomeTableHeaderView()
    }
}
