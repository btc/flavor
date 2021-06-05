//
//  Color+Style.swift
//  MVP1
//
//  Created by Brian Tiger Chow on 5/7/21.
//
import UIKit
import SwiftUI

let featureEnabledOffWhiteStyle = false

// TODO TabView color not figured out yet

extension UIColor {
    // static let braunBackground = UIColor(red: 0.92, green: 0.96, blue: 0.93, alpha: 1.00)
    static let braunBackground = UIColor.white

    static let braunPaleOrange = UIColor(red: 0.94, green: 0.88, blue: 0.72, alpha: 1.00)
    static let braunPaleBlue = UIColor(red: 0.60, green: 0.71, blue: 0.77, alpha: 1.00)

    static let braunIntenseOrange = UIColor(red: 0.99, green: 0.49, blue: 0.04, alpha: 1.00)
    static let braunIntenseBlue = UIColor(red: 0.35, green: 0.58, blue: 0.80, alpha: 1.00)

    static let braunDarkOrange = UIColor(red: 0.86, green: 0.28, blue: 0.04, alpha: 1.00)
    static let braunDarkBlue = UIColor(red: 0.01, green: 0.32, blue: 0.63, alpha: 1.00)
}

extension Font {
    // static let braunBackground = UIColor(red: 0.92, green: 0.96, blue: 0.93, alpha: 1.00)
    static func appCustomDetail(size: CGFloat) -> Self {
        Self.custom("Bookish-Off-White-Regular", size: size)
    }
}

extension UIFont {
    static func appCustomTitle(size: CGFloat) -> Self {
        Self.init(name: "Helvetica-Bold", size: size)!
    }

    static func appCustomDetail(size: CGFloat) -> Self {
        Self.init(name: "Bookish-Off-White-Regular", size: size)!
    }
}

func configureGlobalStyles() {
    guard featureEnabledOffWhiteStyle else {
        return
    }
    UISearchBar.appearance().tintColor = .braunBackground
    UINavigationBar.appearance().tintColor = .braunBackground
}

func style(tableViewCell cell: UITableViewCell) {
    guard featureEnabledOffWhiteStyle else {
        return
    }
    let v = UIView()
    v.backgroundColor = .braunPaleBlue
    cell.selectedBackgroundView = v
    cell.backgroundColor = .braunBackground
    cell.textLabel?.textColor = .braunIntenseBlue
}

func style(tableViewHeader view: UIView) {
    guard featureEnabledOffWhiteStyle else {
        return
    }
    guard let header = view as? UITableViewHeaderFooterView else {
        return
    }
    header.tintColor = .braunPaleBlue
    header.textLabel?.textColor = .white
}

func style(tableViewController vc: UITableViewController) {
    guard featureEnabledOffWhiteStyle else {
        return
    }
    vc.view.backgroundColor = .braunBackground
}

func style(searchController c: UISearchController) {
    guard featureEnabledOffWhiteStyle else {
        return
    }


    // search text
    if let t = c.searchBar.value(forKey: "searchField") as? UITextField {
        t.textColor = .braunIntenseBlue
    }

    // cancel text
    c.searchBar.tintColor = .braunIntenseBlue
}


func style(navigationController nc: UINavigationController) {
    guard featureEnabledOffWhiteStyle else {
        return
    }
    nc.navigationBar.barTintColor = .braunBackground
    nc.navigationBar.titleTextAttributes = [
        .foregroundColor : UIColor.braunIntenseBlue
    ]
    nc.navigationBar.largeTitleTextAttributes = [
        .foregroundColor : UIColor.braunIntenseBlue
    ]
}
