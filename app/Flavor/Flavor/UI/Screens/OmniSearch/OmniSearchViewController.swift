//
//  OmniSearchViewController.swift
//  Flavor
//
//  Created by Brian Tiger Chow on 11/21/21.
//

import Foundation
import UIKit

class OmniSearchViewController: UIViewController {
    private let sharePairings: SharePairings

    init(sharePairings: SharePairings) {
        self.sharePairings = sharePairings

        super.init(nibName: nil, bundle: nil)
    }

    required init?(coder: NSCoder) {
        fatalError("init(coder:) has not been implemented")
    }
}
