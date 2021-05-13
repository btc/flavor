//
//  SearchStrategyProtocol.swift
//  MVP1 (iOS)
//
//  Created by Brian Tiger Chow on 5/12/21.
//

import UIKit

protocol SearchStrategy {
    // TODO: impacts presCtx, obscuresBG
    func usesSearchResultsController() -> Bool
    func title() -> String
    func tableHeaderView() -> UIView?
    func tableFooterView() -> UIView?
    func searchPlaceholder() -> String?
    func largeTitleDisplayMode() -> UINavigationItem.LargeTitleDisplayMode
    func hidesSearchBarWhenScrolling() -> Bool
}
