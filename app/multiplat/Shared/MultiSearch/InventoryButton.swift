//
//  InventoryButton.swift
//  MVP1 (iOS)
//
//  Created by Brian Tiger Chow on 6/6/21.
//

import Foundation
import UIKit

class InventoryButton: UIButton {

    override func hitTest(_ point: CGPoint, with event: UIEvent?) -> UIView? {

        let pf = layer.presentation()!.frame
        // note, that is in the space of our superview

        let p = self.convert(point, to: superview!)

        if pf.contains(p) { return self }
        return nil
    }

    func animate() {

        /*
         this nested transition spins the icon

         for future iterations of this animation, see:
         https://developer.apple.com/videos/play/wwdc2017/230/

         */

        let direction: UIView.AnimationOptions = .transitionFlipFromLeft

        UIView.transition(with: self, duration: 0.1, options: direction, animations: nil) { _ in
            UIView.transition(with: self, duration: 0.1, options: direction, animations: nil) { _ in
                UIView.transition(with: self, duration: 0.1, options: direction, animations: nil) { _ in
                    UIView.transition(with: self, duration: 0.3, options: direction, animations: nil) { _ in
                    }
                }
            }
        }
    }
}
