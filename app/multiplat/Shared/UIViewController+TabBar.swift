//
//  UIViewController+TabBar.swift
//  MVP1 (iOS)
//
//  Created by Brian Tiger Chow on 6/12/21.
//

import Foundation
import UIKit

extension UIViewController {
    
    func changeTabBarAriel(hidden: Bool){
        guard let tabBar = self.tabBarController?.tabBar else { return; }
        if tabBar.isHidden == hidden{ return }
        let frame = tabBar.frame
        let offset = hidden ? frame.size.height : -frame.size.height
        let duration:TimeInterval = 0.5
        tabBar.isHidden = false

        UIView.animate(withDuration: duration, animations: {
            tabBar.frame = frame.offsetBy(dx: 0, dy: offset)
        }, completion: { (true) in
            tabBar.isHidden = hidden
        })
    }

    func changeTabBarAnish(hidden: Bool) {
        guard let tabBar = self.tabBarController?.tabBar else { return }
        let offset = hidden ?
            UIScreen.main.bounds.size.height :
            UIScreen.main.bounds.size.height - tabBar.frame.size.height
        if offset == tabBar.frame.origin.y { return }
        let duration:TimeInterval = 0.5
        UIView.animate(withDuration: duration,
                       animations: {tabBar.frame.origin.y = offset},
                       completion:nil)
    }
}

extension UIScrollView {
    func shouldHideTabBar() -> Bool {
        return panGestureRecognizer.translation(in: self).y < -0.1
    }
}
