//
//  CollectionViewPresentation.swift
//  MVP1 (iOS)
//
//  Created by Brian Tiger Chow on 5/31/21.
//

import Foundation
import UIKit

class CollectionViewPresentation {
    static func foo() {
        
    }
}

class CollectionHeader: UICollectionReusableView {
    func foo() {
        let config = UIListContentConfiguration.plainHeader()
        _ = config.makeContentView()
    }
}
