//
//  InventoryButton.swift
//  MVP1 (iOS)
//
//  Created by Brian Tiger Chow on 6/6/21.
//

import Foundation
import UIKit

class InventoryButton: UIButton {   
    func animate() {
        /*
         this nested transition spins the icon

         for future iterations of this animation, see:
         https://developer.apple.com/videos/play/wwdc2017/230/

         */
        UIView.transition(with: self, duration: 1.0, options: .transitionFlipFromLeft, animations: nil) { _ in
            UIView.transition(with: self, duration: 2.0, options: .transitionFlipFromLeft, animations: nil)
        }
    }
}
